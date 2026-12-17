//! OOXML package bridge: preserve template chart/drawing parts, inject cached
//! formula values, patch chart anchors/ranges and enable `fullCalcOnLoad`.

use std::collections::{HashMap, HashSet};
use std::io::{Cursor, Read, Write};

use crate::error::{AppError, AppErrorCode};
use crate::excel::chart_patcher::{patch_chart_xml, patch_drawing_xml};
use crate::excel::recalculator::{format_evaluated_number, EvaluatedValue};
use crate::excel::workbook_utils::parse_cell_coord;

type CellKey = (String, u32, u32);

const CHART_CONTENT_TYPE: &str =
    "application/vnd.openxmlformats-officedocument.drawingml.chart+xml";
const DRAWING_REL_TYPE: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/drawing";

fn package_error(message: impl Into<String>) -> AppError {
    AppError::new(AppErrorCode::TemplateInvalid, message.into())
}

fn xml_escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&apos;"),
            other => escaped.push(other),
        }
    }
    escaped
}

fn xml_unescape(text: &str) -> String {
    text.replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

fn extract_attribute(tag: &str, attribute: &str) -> Option<String> {
    let needle_quoted = format!("{attribute}=\"");
    if let Some(start) = tag.find(&needle_quoted) {
        let value_start = start + needle_quoted.len();
        let end = tag[value_start..].find('"')? + value_start;
        return Some(xml_unescape(&tag[value_start..end]));
    }
    let needle_single = format!("{attribute}='");
    if let Some(start) = tag.find(&needle_single) {
        let value_start = start + needle_single.len();
        let end = tag[value_start..].find('\'')? + value_start;
        return Some(xml_unescape(&tag[value_start..end]));
    }
    None
}

fn remove_attribute(tag: &str, attribute: &str) -> String {
    for quote in ['"', '\''] {
        let needle = format!(" {attribute}={quote}");
        if let Some(start) = tag.find(&needle) {
            let value_start = start + needle.len();
            if let Some(end_rel) = tag[value_start..].find(quote) {
                let end = value_start + end_rel + 1;
                let mut cleaned = String::with_capacity(tag.len());
                cleaned.push_str(&tag[..start]);
                cleaned.push_str(&tag[end..]);
                return cleaned;
            }
        }
    }
    tag.to_string()
}

fn insert_attribute_before_close(tag: &str, attribute: &str, value: &str) -> String {
    let trimmed_end = tag.trim_end();
    if let Some(prefix) = trimmed_end.strip_suffix("/>") {
        format!("{prefix} {attribute}=\"{value}\"/>")
    } else if let Some(prefix) = trimmed_end.strip_suffix('>') {
        format!("{prefix} {attribute}=\"{value}\">")
    } else {
        tag.to_string()
    }
}

fn patch_calc_pr(workbook_xml: &str) -> String {
    let Some(start) = workbook_xml.find("<calcPr") else {
        if let Some(sheets_end) = workbook_xml.find("</sheets>") {
            let insert_at = sheets_end + "</sheets>".len();
            let mut result = String::with_capacity(workbook_xml.len() + 40);
            result.push_str(&workbook_xml[..insert_at]);
            result.push_str("<calcPr fullCalcOnLoad=\"1\"/>");
            result.push_str(&workbook_xml[insert_at..]);
            return result;
        }
        return workbook_xml.to_string();
    };
    let Some(rel_end) = workbook_xml[start..].find('>') else {
        return workbook_xml.to_string();
    };
    let end = start + rel_end + 1;
    let tag = &workbook_xml[start..end];
    let cleaned = remove_attribute(tag, "fullCalcOnLoad");
    let patched = insert_attribute_before_close(&cleaned, "fullCalcOnLoad", "1");
    let mut result = String::with_capacity(workbook_xml.len() + 20);
    result.push_str(&workbook_xml[..start]);
    result.push_str(&patched);
    result.push_str(&workbook_xml[end..]);
    result
}

fn ensure_content_type_override(content_types: &str, part_name: &str, content_type: &str) -> String {
    let part_marker = format!("PartName=\"/{part_name}\"");
    if content_types.contains(&part_marker) {
        return content_types.to_string();
    }
    let override_tag = format!(
        "<Override PartName=\"/{part_name}\" ContentType=\"{content_type}\"/>"
    );
    if let Some(end) = content_types.rfind("</Types>") {
        let mut result = String::with_capacity(content_types.len() + override_tag.len());
        result.push_str(&content_types[..end]);
        result.push_str(&override_tag);
        result.push_str(&content_types[end..]);
        result
    } else {
        content_types.to_string()
    }
}

fn sheet_parts_by_name(workbook_xml: &str, rels_xml: &str) -> HashMap<String, String> {
    let mut rel_targets: HashMap<String, String> = HashMap::new();
    let mut cursor = 0usize;
    while let Some(rel_pos) = rels_xml[cursor..].find("<Relationship ") {
        let start = cursor + rel_pos;
        let Some(end_rel) = rels_xml[start..].find('>') else {
            break;
        };
        let end = start + end_rel;
        let tag = &rels_xml[start..end + 1];
        if let (Some(id), Some(target)) = (
            extract_attribute(tag, "Id"),
            extract_attribute(tag, "Target"),
        ) {
            rel_targets.insert(id, target);
        }
        cursor = end + 1;
    }

    let mut sheet_parts = HashMap::new();
    let mut cursor = 0usize;
    while let Some(sheet_pos) = workbook_xml[cursor..].find("<sheet ") {
        let start = cursor + sheet_pos;
        let Some(end_rel) = workbook_xml[start..].find('>') else {
            break;
        };
        let end = start + end_rel;
        let tag = &workbook_xml[start..end + 1];
        if let (Some(name), Some(rid)) = (
            extract_attribute(tag, "name"),
            extract_attribute(tag, "r:id"),
        ) {
            if let Some(target) = rel_targets.get(&rid) {
                let normalized = if let Some(stripped) = target.strip_prefix('/') {
                    stripped.to_string()
                } else {
                    format!("xl/{}", target.trim_start_matches("./"))
                };
                sheet_parts.insert(name, normalized);
            }
        }
        cursor = end + 1;
    }
    sheet_parts
}

fn replace_cell_start_tag_type(start_tag: &str, value: &EvaluatedValue) -> String {
    let mut tag = remove_attribute(start_tag, "t");
    match value {
        EvaluatedValue::Text(_) => {
            tag = insert_attribute_before_close(&tag, "t", "str");
        }
        EvaluatedValue::Bool(_) => {
            tag = insert_attribute_before_close(&tag, "t", "b");
        }
        EvaluatedValue::Number(_) | EvaluatedValue::Blank => {}
    }
    tag
}

fn cached_value_xml(value: &EvaluatedValue) -> String {
    match value {
        EvaluatedValue::Number(number) => format!("<v>{}</v>", format_evaluated_number(*number)),
        EvaluatedValue::Text(text) => format!("<v>{}</v>", xml_escape(text)),
        EvaluatedValue::Bool(flag) => format!("<v>{}</v>", if *flag { "1" } else { "0" }),
        EvaluatedValue::Blank => "<v/>".to_string(),
    }
}

fn inject_cached_values(
    sheet_xml: &str,
    sheet_name: &str,
    values: &HashMap<CellKey, EvaluatedValue>,
) -> String {
    let lookup: HashMap<(u32, u32), &EvaluatedValue> = values
        .iter()
        .filter(|((name, _, _), _)| name == sheet_name)
        .map(|((_, col, row), value)| ((*col, *row), value))
        .collect();
    if lookup.is_empty() {
        return sheet_xml.to_string();
    }

    let mut result = String::with_capacity(sheet_xml.len() + 64);
    let mut cursor = 0usize;
    while let Some(rel_start) = sheet_xml[cursor..].find("<c ") {
        let start = cursor + rel_start;
        result.push_str(&sheet_xml[cursor..start]);
        let Some(rel_tag_end) = sheet_xml[start..].find('>') else {
            result.push_str(&sheet_xml[start..]);
            return result;
        };
        let tag_end = start + rel_tag_end;
        let start_tag = &sheet_xml[start..=tag_end];
        if start_tag.ends_with("/>") {
            result.push_str(start_tag);
            cursor = tag_end + 1;
            continue;
        }
        let Some(rel_close) = sheet_xml[tag_end + 1..].find("</c>") else {
            result.push_str(&sheet_xml[start..]);
            return result;
        };
        let close_start = tag_end + 1 + rel_close;
        let close_end = close_start + "</c>".len();

        let Some(coord_text) = extract_attribute(start_tag, "r") else {
            result.push_str(&sheet_xml[start..close_end]);
            cursor = close_end;
            continue;
        };
        let Some((col, row)) = parse_cell_coord(&coord_text) else {
            result.push_str(&sheet_xml[start..close_end]);
            cursor = close_end;
            continue;
        };
        let Some(value) = lookup.get(&(col, row)) else {
            result.push_str(&sheet_xml[start..close_end]);
            cursor = close_end;
            continue;
        };

        let inner = &sheet_xml[tag_end + 1..close_start];
        let inner_without_v = remove_value_element(inner);
        let new_start = replace_cell_start_tag_type(start_tag, value);
        result.push_str(&new_start);
        result.push_str(&inner_without_v);
        result.push_str(&cached_value_xml(value));
        result.push_str("</c>");
        cursor = close_end;
    }
    result.push_str(&sheet_xml[cursor..]);
    result
}

fn remove_value_element(inner: &str) -> String {
    if let Some(start) = inner.find("<v") {
        let Some(rel_end) = inner[start..].find('>') else {
            return inner.to_string();
        };
        let tag_end = start + rel_end;
        if inner[start..=tag_end].ends_with("/>") {
            let mut result = String::with_capacity(inner.len());
            result.push_str(&inner[..start]);
            result.push_str(&inner[tag_end + 1..]);
            return result;
        }
        if let Some(rel_close) = inner[tag_end + 1..].find("</v>") {
            let close_end = tag_end + 1 + rel_close + "</v>".len();
            let mut result = String::with_capacity(inner.len());
            result.push_str(&inner[..start]);
            result.push_str(&inner[close_end..]);
            return result;
        }
    }
    inner.to_string()
}

fn read_zip_entries(bytes: &[u8]) -> Result<Vec<(String, Vec<u8>)>, AppError> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes))
        .map_err(|err| package_error(format!("Không đọc được gói XLSX: {err}")))?;
    let mut entries = Vec::new();
    for index in 0..archive.len() {
        let mut file = archive
            .by_index(index)
            .map_err(|err| package_error(format!("Không đọc được tệp trong XLSX: {err}")))?;
        if file.is_dir() {
            continue;
        }
        let mut data = Vec::new();
        file.read_to_end(&mut data)
            .map_err(|err| package_error(format!("Không đọc được nội dung XLSX: {err}")))?;
        entries.push((file.name().to_string(), data));
    }
    Ok(entries)
}

fn write_zip_entries(entries: &[(String, Vec<u8>)]) -> Result<Vec<u8>, AppError> {
    let mut cursor = Cursor::new(Vec::new());
    {
        let mut writer = zip::ZipWriter::new(&mut cursor);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        for (name, data) in entries {
            writer
                .start_file(name, options)
                .map_err(|err| package_error(format!("Không ghi được gói XLSX: {err}")))?;
            writer
                .write_all(data)
                .map_err(|err| package_error(format!("Không ghi được nội dung XLSX: {err}")))?;
        }
        writer
            .finish()
            .map_err(|err| package_error(format!("Không hoàn tất gói XLSX: {err}")))?;
    }
    Ok(cursor.into_inner())
}

fn entry_map(entries: &[(String, Vec<u8>)]) -> HashMap<String, Vec<u8>> {
    entries
        .iter()
        .map(|(name, data)| (name.clone(), data.clone()))
        .collect()
}

/// Finalize the generated XLSX package:
/// - inject recalculated cached `<v>` values into formula cells,
/// - set `calcPr@fullCalcOnLoad="1"`,
/// - restore the template chart/drawing parts (which umya does not preserve),
/// - patch the chart anchor and series/category ranges for `last_member_row`.
pub fn finalize_package(
    generated_bytes: &[u8],
    template_bytes: &[u8],
    values: &HashMap<CellKey, EvaluatedValue>,
    last_member_row: u32,
) -> Result<Vec<u8>, AppError> {
    let generated = read_zip_entries(generated_bytes)?;
    let template = read_zip_entries(template_bytes)?;
    let generated_map = entry_map(&generated);

    let workbook_xml = generated_map
        .get("xl/workbook.xml")
        .ok_or_else(|| package_error("Gói XLSX kết quả thiếu xl/workbook.xml."))?;
    let workbook_rels = generated_map
        .get("xl/_rels/workbook.xml.rels")
        .map(|data| String::from_utf8_lossy(data).into_owned())
        .unwrap_or_default();
    let workbook_xml_str = String::from_utf8_lossy(workbook_xml).into_owned();
    let sheet_parts = sheet_parts_by_name(&workbook_xml_str, &workbook_rels);

    let mut order: Vec<String> = Vec::new();
    let mut parts: HashMap<String, Vec<u8>> = HashMap::new();
    let mut seen: HashSet<String> = HashSet::new();
    for (name, data) in generated {
        if seen.insert(name.clone()) {
            order.push(name.clone());
        }
        parts.insert(name, data);
    }

    // Patch workbook.xml calcPr.
    parts.insert(
        "xl/workbook.xml".to_string(),
        patch_calc_pr(&workbook_xml_str).into_bytes(),
    );

    // Inject cached values into every worksheet part.
    for (sheet_name, part) in &sheet_parts {
        if let Some(xml_bytes) = parts.get(part) {
            let xml = String::from_utf8_lossy(xml_bytes).into_owned();
            let patched = inject_cached_values(&xml, sheet_name, values);
            parts.insert(part.clone(), patched.into_bytes());
        }
    }

    // Restore chart/drawing parts from the template, patched for this export.
    let mut template_chart_parts: HashMap<String, Vec<u8>> = HashMap::new();
    let mut template_drawing_xml_parts: Vec<String> = Vec::new();
    for (name, data) in &template {
        let is_chart = name.starts_with("xl/charts/") && name.ends_with(".xml");
        let is_drawing_xml =
            name.starts_with("xl/drawings/") && name.ends_with(".xml") && !name.contains("_rels/");
        let is_drawing_rel = name.starts_with("xl/drawings/_rels/") && name.ends_with(".rels");
        if !(is_chart || is_drawing_xml || is_drawing_rel) {
            continue;
        }
        let patched_data = if is_chart {
            let xml = String::from_utf8_lossy(data).into_owned();
            patch_chart_xml(&xml, last_member_row)?.into_bytes()
        } else if is_drawing_xml {
            let xml = String::from_utf8_lossy(data).into_owned();
            patch_drawing_xml(&xml, last_member_row)?.into_bytes()
        } else {
            data.clone()
        };
        if is_drawing_xml {
            template_drawing_xml_parts.push(name.clone());
        }
        template_chart_parts.insert(name.clone(), patched_data);
    }

    for (name, data) in &template_chart_parts {
        if !parts.contains_key(name) {
            order.push(name.clone());
        }
        parts.insert(name.clone(), data.clone());
    }

    // Ensure content types include overrides for every restored chart part.
    if let Some(content_types) = parts.get("[Content_Types].xml") {
        let mut xml = String::from_utf8_lossy(content_types).into_owned();
        for name in template_chart_parts.keys() {
            if name.starts_with("xl/charts/") && name.ends_with(".xml") {
                xml = ensure_content_type_override(&xml, name, CHART_CONTENT_TYPE);
            }
        }
        parts.insert("[Content_Types].xml".to_string(), xml.into_bytes());
    }

    // Ensure the Dashboard worksheet references the restored drawing part.
    if let Some(dashboard_part) = sheet_parts.get(crate::constants::sheets::SHEET_DASHBOARD) {
        let drawing_file_name = template_drawing_xml_parts
            .first()
            .and_then(|name| name.rsplit('/').next())
            .unwrap_or("drawing1.xml")
            .to_string();
        let drawing_rid = ensure_sheet_drawing_reference(
            &mut parts,
            dashboard_part,
            &drawing_file_name,
            &summary_drawing_rid(&generated_map, dashboard_part),
        );
        let _ = drawing_rid;
    }

    // Ensure the drawing part also has a working relationship if template
    // already provides it; template copying above handles that case.

    let final_entries: Vec<(String, Vec<u8>)> = order
        .into_iter()
        .filter_map(|name| parts.remove(&name).map(|data| (name, data)))
        .collect();
    write_zip_entries(&final_entries)
}

fn summary_drawing_rid(
    generated_map: &HashMap<String, Vec<u8>>,
    sheet_part: &str,
) -> String {
    let file_name = sheet_part.rsplit('/').next().unwrap_or(sheet_part);
    let rels_name = format!(
        "xl/worksheets/_rels/{}.rels",
        file_name
    );
    if let Some(rels) = generated_map.get(&rels_name) {
        let rels = String::from_utf8_lossy(rels);
        let mut cursor = 0usize;
        while let Some(pos) = rels[cursor..].find("<Relationship ") {
            let start = cursor + pos;
            let Some(end_rel) = rels[start..].find('>') else {
                break;
            };
            let end = start + end_rel;
            let tag = &rels[start..end + 1];
            if extract_attribute(tag, "Type").as_deref() == Some(DRAWING_REL_TYPE) {
                if let Some(id) = extract_attribute(tag, "Id") {
                    return id;
                }
            }
            cursor = end + 1;
        }
    }
    "rId1".to_string()
}

fn ensure_sheet_drawing_reference(
    parts: &mut HashMap<String, Vec<u8>>,
    sheet_part: &str,
    drawing_file_name: &str,
    preferred_rid: &str,
) -> String {
    // Patch the worksheet XML to include `<drawing r:id="..."/>` if missing.
    if let Some(sheet_bytes) = parts.get(sheet_part) {
        let mut xml = String::from_utf8_lossy(sheet_bytes).into_owned();
        let rid = preferred_rid.to_string();
        if !xml.contains("<drawing ") {
            if let Some(end) = xml.rfind("</worksheet>") {
                let drawing_tag = format!("<drawing r:id=\"{rid}\"/>");
                xml.insert_str(end, &drawing_tag);
                parts.insert(sheet_part.to_string(), xml.into_bytes());
            }
        }
    }

    let file_name = sheet_part.rsplit('/').next().unwrap_or(sheet_part);
    let rels_name = format!("xl/worksheets/_rels/{}.rels", file_name);
    let mut rels = parts
        .get(&rels_name)
        .map(|data| String::from_utf8_lossy(data).into_owned())
        .unwrap_or_else(|| {
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"></Relationships>".to_string()
        });
    if !rels.contains(DRAWING_REL_TYPE) {
        let rel = format!(
            "<Relationship Id=\"{preferred_rid}\" Type=\"{DRAWING_REL_TYPE}\" Target=\"../drawings/{drawing_file_name}\"/>"
        );
        if let Some(end) = rels.rfind("</Relationships>") {
            rels.insert_str(end, &rel);
        }
        parts.insert(rels_name, rels.into_bytes());
    }
    preferred_rid.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_attributes_and_removes_or_inserts_them() {
        let tag = r#"<c r="D9" s="11" t="s">"#;
        assert_eq!(extract_attribute(tag, "r").as_deref(), Some("D9"));
        assert_eq!(extract_attribute(tag, "s").as_deref(), Some("11"));
        assert_eq!(extract_attribute(tag, "missing"), None);
        let cleaned = remove_attribute(tag, "t");
        assert_eq!(cleaned, r#"<c r="D9" s="11">"#);
        assert_eq!(
            insert_attribute_before_close(&cleaned, "t", "str"),
            r#"<c r="D9" s="11" t="str">"#
        );
        let self_closing = r#"<calcPr calcId="1"/>"#;
        assert_eq!(
            insert_attribute_before_close(self_closing, "fullCalcOnLoad", "1"),
            r#"<calcPr calcId="1" fullCalcOnLoad="1"/>"#
        );
    }

    #[test]
    fn calc_pr_patch_sets_full_calc_on_load_and_keeps_calc_id() {
        let workbook = r#"<workbook><sheets></sheets><calcPr calcId="191029"/></workbook>"#;
        let patched = patch_calc_pr(workbook);
        assert!(patched.contains("calcId=\"191029\""));
        assert!(patched.contains("fullCalcOnLoad=\"1\""));

        let already = r#"<workbook><calcPr fullCalcOnLoad="0"/></workbook>"#;
        let patched = patch_calc_pr(already);
        assert!(patched.contains("fullCalcOnLoad=\"1\""));
        assert!(!patched.contains("fullCalcOnLoad=\"0\""));

        let missing = r#"<workbook><sheets></sheets></workbook>"#;
        let patched = patch_calc_pr(missing);
        assert!(patched.contains("<calcPr fullCalcOnLoad=\"1\"/>"));
    }

    #[test]
    fn cached_values_are_injected_preserving_formula_and_style() {
        let sheet_xml = r#"<worksheet><sheetData><row r="9"><c r="D9" s="11"><f>$H$5*$C$5-1.5</f><v>0</v></c><c r="M9" s="12" t="str"><f>IF(1=1,"a","b")</f><v>old</v></c><c r="N9" s="13"><v>7</v></c></row></sheetData></worksheet>"#;
        let mut values: HashMap<CellKey, EvaluatedValue> = HashMap::new();
        values.insert(("S".to_string(), 4, 9), EvaluatedValue::Number(158.5));
        values.insert(
            ("S".to_string(), 13, 9),
            EvaluatedValue::Text("【要警戒 / Cảnh báo】".to_string()),
        );
        let patched = inject_cached_values(sheet_xml, "S", &values);
        assert!(patched.contains(r#"<c r="D9" s="11"><f>$H$5*$C$5-1.5</f><v>158.5</v></c>"#));
        assert!(patched.contains("<c r=\"M9\" s=\"12\" t=\"str\"><f>IF(1=1,\"a\",\"b\")</f><v>【要警戒 / Cảnh báo】</v></c>"));
        assert!(patched.contains(r#"<c r="N9" s="13"><v>7</v></c>"#));
        assert!(!patched.contains(">old<"));
        assert!(!patched.contains("<v>0</v>"));
    }

    #[test]
    fn text_and_bool_values_are_escaped_and_typed() {
        let sheet_xml = r#"<worksheet><sheetData><c r="A1"><f>X</f></c><c r="A2"><f>Y</f></c><c r="A3"><f>Z</f></c></sheetData></worksheet>"#;
        let mut values = HashMap::new();
        values.insert(("S".to_string(), 1, 1), EvaluatedValue::Text("a < b & \"c\"".to_string()));
        values.insert(("S".to_string(), 1, 2), EvaluatedValue::Bool(true));
        values.insert(("S".to_string(), 1, 3), EvaluatedValue::Blank);
        let patched = inject_cached_values(sheet_xml, "S", &values);
        assert!(patched.contains(r#"<c r="A1" t="str"><f>X</f><v>a &lt; b &amp; &quot;c&quot;</v></c>"#));
        assert!(patched.contains(r#"<c r="A2" t="b"><f>Y</f><v>1</v></c>"#));
        assert!(patched.contains(r#"<c r="A3"><f>Z</f><v/></c>"#));
    }

    #[test]
    fn sheet_parts_are_mapped_from_workbook_and_rels() {
        let workbook = r#"<workbook><sheets><sheet name="実績稼働時間" sheetId="1" r:id="rId1"/><sheet name="集計_Dashboard" sheetId="2" r:id="rId2"/></sheets></workbook>"#;
        let rels = r#"<Relationships><Relationship Id="rId1" Type="worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="worksheet" Target="worksheets/sheet2.xml"/></Relationships>"#;
        let parts = sheet_parts_by_name(workbook, rels);
        assert_eq!(
            parts.get("実績稼働時間").map(String::as_str),
            Some("xl/worksheets/sheet1.xml")
        );
        assert_eq!(
            parts.get("集計_Dashboard").map(String::as_str),
            Some("xl/worksheets/sheet2.xml")
        );
    }
}
