//! Patch drawing anchors and chart series/category ranges in OOXML XML strings.

use crate::constants::excel_layout::dashboard::{
    dashboard_chart_anchor_row, DASHBOARD_FIRST_MEMBER_ROW,
};
use crate::constants::sheets::SHEET_DASHBOARD;
use crate::error::{AppError, AppErrorCode};
use crate::constants::excel_layout::formulas::sheet_ref;
use crate::excel::workbook_utils::{col_letter_from_index, parse_cell_coord};

/// Replace the content of the first `<tag>...</tag>` occurrence inside `xml`.
fn replace_first_element_text(xml: &str, open_tag: &str, close_tag: &str, new_text: &str) -> Option<String> {
    let start = xml.find(open_tag)?;
    let content_start = start + open_tag.len();
    let end = xml[content_start..].find(close_tag)? + content_start;
    let mut result = String::with_capacity(xml.len() + new_text.len());
    result.push_str(&xml[..content_start]);
    result.push_str(new_text);
    result.push_str(&xml[end..]);
    Some(result)
}

/// Patch the chart drawing anchor to `A{last_member_row + 2}`.
///
/// In the 0-based drawing coordinates, `from.row = last_member_row + 1` and
/// `from.col = 0`.
pub fn patch_drawing_xml(xml: &str, last_member_row: u32) -> Result<String, AppError> {
    let Some(from_start) = xml.find("<xdr:from>") else {
        return Ok(xml.to_string());
    };
    let from_content_start = from_start + "<xdr:from>".len();
    let Some(from_end_rel) = xml[from_content_start..].find("</xdr:from>") else {
        return Err(AppError::new(
            AppErrorCode::TemplateInvalid,
            "XML drawing của biểu đồ thiếu thẻ </xdr:from>.",
        ));
    };
    let from_end = from_content_start + from_end_rel;

    let target_zero_based_row = dashboard_chart_anchor_row(last_member_row) - 1;
    let block = &xml[from_content_start..from_end];
    let patched_block = replace_first_element_text(
        block,
        "<xdr:row>",
        "</xdr:row>",
        &target_zero_based_row.to_string(),
    )
    .ok_or_else(|| {
        AppError::new(
            AppErrorCode::TemplateInvalid,
            "XML drawing của biểu đồ thiếu thẻ <xdr:row>.",
        )
    })?;
    let patched_block = replace_first_element_text(
        &patched_block,
        "<xdr:col>",
        "</xdr:col>",
        "0",
    )
    .unwrap_or(patched_block);

    let mut result = String::with_capacity(xml.len() + 16);
    result.push_str(&xml[..from_content_start]);
    result.push_str(&patched_block);
    result.push_str(&xml[from_end..]);
    Ok(result)
}

fn patch_formula_ref(reference: &str, last_member_row: u32) -> String {
    let trimmed = reference.trim();
    let Some((sheet_part, range_part)) = trimmed.split_once('!') else {
        return reference.to_string();
    };
    let dashboard_unquoted = sheet_ref(SHEET_DASHBOARD);
    let dashboard_raw = SHEET_DASHBOARD;
    if sheet_part != dashboard_unquoted && sheet_part != dashboard_raw {
        return reference.to_string();
    }
    let Some((start_part, end_part)) = range_part.split_once(':') else {
        return reference.to_string();
    };
    let Some((start_col, start_row)) = parse_cell_coord(start_part) else {
        return reference.to_string();
    };
    let Some((end_col, end_row)) = parse_cell_coord(end_part) else {
        return reference.to_string();
    };
    if start_row != DASHBOARD_FIRST_MEMBER_ROW || end_row < start_row {
        return reference.to_string();
    }
    let new_range = format!(
        "${}${}:${}${}",
        col_letter_from_index(start_col),
        start_row,
        col_letter_from_index(end_col),
        last_member_row
    );
    format!("{sheet_part}!{new_range}")
}

/// Patch every chart series/category range on the Dashboard sheet so it spans
/// employees `10..=last_member_row`.
pub fn patch_chart_xml(xml: &str, last_member_row: u32) -> Result<String, AppError> {
    let mut result = String::with_capacity(xml.len() + 64);
    let mut cursor = 0usize;
    while let Some(rel_start) = xml[cursor..].find("<c:f>") {
        let start = cursor + rel_start;
        let content_start = start + "<c:f>".len();
        let Some(end_rel) = xml[content_start..].find("</c:f>") else {
            return Err(AppError::new(
                AppErrorCode::TemplateInvalid,
                "XML biểu đồ thiếu thẻ đóng </c:f>.",
            ));
        };
        let end = content_start + end_rel;
        result.push_str(&xml[cursor..content_start]);
        let original = &xml[content_start..end];
        result.push_str(&patch_formula_ref(original, last_member_row));
        cursor = end;
    }
    result.push_str(&xml[cursor..]);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drawing_anchor_moves_from_template_row_to_last_member_row_plus_two() {
        let drawing = r#"<xdr:wsDr><xdr:oneCellAnchor><xdr:from><xdr:col>0</xdr:col><xdr:colOff>0</xdr:colOff><xdr:row>11</xdr:row><xdr:rowOff>0</xdr:rowOff></xdr:from><xdr:ext cx="1" cy="2"/><xdr:clientData/></xdr:oneCellAnchor></xdr:wsDr>"#;

        let n1 = patch_drawing_xml(drawing, 10).unwrap();
        assert!(n1.contains("<xdr:row>11</xdr:row>"));
        let n3 = patch_drawing_xml(drawing, 12).unwrap();
        assert!(n3.contains("<xdr:row>13</xdr:row>"));
        assert!(n3.contains("<xdr:col>0</xdr:col>"));
        let n10 = patch_drawing_xml(drawing, 19).unwrap();
        assert!(n10.contains("<xdr:row>20</xdr:row>"));
    }

    #[test]
    fn chart_ranges_extend_to_last_member_row_and_keep_series_name() {
        let chart = r#"<c:chartSpace><c:ser><c:tx><c:strRef><c:f>集計_Dashboard!$C$9</c:f></c:strRef></c:tx><c:cat><c:numRef><c:f>集計_Dashboard!$A$10:$A$10</c:f></c:numRef></c:cat><c:val><c:numRef><c:f>集計_Dashboard!$C$10:$C$10</c:f></c:numRef></c:val></c:ser><c:ser><c:val><c:numRef><c:f>集計_Dashboard!$G$10:$G$10</c:f></c:numRef></c:val></c:ser></c:chartSpace>"#;

        let patched = patch_chart_xml(chart, 13).unwrap();
        assert!(patched.contains("<c:f>集計_Dashboard!$C$9</c:f>"));
        assert!(patched.contains("<c:f>集計_Dashboard!$A$10:$A$13</c:f>"));
        assert!(patched.contains("<c:f>集計_Dashboard!$C$10:$C$13</c:f>"));
        assert!(patched.contains("<c:f>集計_Dashboard!$G$10:$G$13</c:f>"));
        assert!(!patched.contains("$C$10:$C$10"));
        // N=1 keeps the template range unchanged.
        let single = patch_chart_xml(chart, 10).unwrap();
        assert_eq!(single, chart);
    }

    #[test]
    fn malformed_drawing_returns_template_invalid() {
        let error = patch_drawing_xml("<xdr:from><xdr:row>1</xdr:row>", 10).unwrap_err();
        assert_eq!(error.code, AppErrorCode::TemplateInvalid);
    }
}
