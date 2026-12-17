//! Helpers for asserting on generated XLSX workbooks in integration tests.
#![allow(dead_code)]

use std::fs::File;
use std::io::Read;
use std::path::Path;

use umya_spreadsheet::{Workbook, Worksheet};

pub fn open_workbook(path: &Path) -> Workbook {
    umya_spreadsheet::reader::xlsx::read(path).expect("output workbook must be readable")
}

pub fn zip_part_names(path: &Path) -> Vec<String> {
    let file = File::open(path).expect("open xlsx zip");
    let mut archive = zip::ZipArchive::new(file).expect("valid zip archive");
    (0..archive.len())
        .filter_map(|index| archive.by_index(index).ok().map(|entry| entry.name().to_string()))
        .collect()
}

pub fn zip_part(path: &Path, name: &str) -> Option<String> {
    let file = File::open(path).expect("open xlsx zip");
    let mut archive = zip::ZipArchive::new(file).expect("valid zip archive");
    let mut entry = archive.by_name(name).ok()?;
    let mut content = String::new();
    entry.read_to_string(&mut content).ok()?;
    Some(content)
}

pub fn find_part_with_prefix(path: &Path, prefix: &str) -> Option<String> {
    zip_part_names(path)
        .into_iter()
        .find(|name| name.starts_with(prefix))
}

pub fn sheet_xml(path: &Path, sheet_name: &str) -> String {
    let file = File::open(path).expect("open xlsx zip");
    let mut archive = zip::ZipArchive::new(file).expect("valid zip archive");
    let mut workbook = String::new();
    archive
        .by_name("xl/workbook.xml")
        .expect("workbook.xml")
        .read_to_string(&mut workbook)
        .unwrap();
    let mut rels = String::new();
    archive
        .by_name("xl/_rels/workbook.xml.rels")
        .expect("workbook rels")
        .read_to_string(&mut rels)
        .unwrap();
    let sheet_tag_start = workbook
        .find(&format!("name=\"{sheet_name}\""))
        .map(|pos| {
            let start = workbook[..pos].rfind("<sheet ").unwrap_or(pos);
            let end = workbook[pos..].find('>').unwrap() + pos;
            &workbook[start..=end]
        })
        .expect("sheet entry present");
    let rid_start = sheet_tag_start.find("r:id=\"").expect("r:id") + "r:id=\"".len();
    let rid_end = sheet_tag_start[rid_start..].find('"').unwrap() + rid_start;
    let rid = &sheet_tag_start[rid_start..rid_end];
    let rel_pos = rels
        .find(&format!("Id=\"{rid}\""))
        .expect("relationship exists");
    let rel_end = rels[rel_pos..].find('>').unwrap() + rel_pos;
    let rel_tag = &rels[rel_pos..=rel_end];
    let target_start = rel_tag.find("Target=\"").expect("target") + "Target=\"".len();
    let target_end = rel_tag[target_start..].find('"').unwrap() + target_start;
    let target = &rel_tag[target_start..target_end];
    let part_name = if let Some(stripped) = target.strip_prefix('/') {
        stripped.to_string()
    } else {
        format!("xl/{}", target.trim_start_matches("./"))
    };
    let mut content = String::new();
    archive
        .by_name(&part_name)
        .expect("sheet xml part")
        .read_to_string(&mut content)
        .unwrap();
    content
}

pub fn formula(workbook: &Workbook, sheet: &str, coord: &str) -> String {
    workbook
        .sheet_by_name(sheet)
        .expect("sheet exists")
        .cell(coord)
        .map(|cell| cell.formula().to_string())
        .unwrap_or_default()
}

pub fn value(workbook: &Workbook, sheet: &str, coord: &str) -> String {
    workbook
        .sheet_by_name(sheet)
        .expect("sheet exists")
        .value(coord)
}

pub fn number(workbook: &Workbook, sheet: &str, coord: &str) -> f64 {
    workbook
        .sheet_by_name(sheet)
        .expect("sheet exists")
        .cell(coord)
        .and_then(|cell| cell.value_number())
        .unwrap_or_else(|| panic!("cell {sheet}!{coord} must be numeric"))
}

pub fn fill_argb(sheet: &Worksheet, coord: &str) -> Option<String> {
    sheet
        .style(coord)
        .fill()
        .and_then(|fill| fill.pattern_fill())
        .and_then(|pattern| pattern.foreground_color())
        .map(|color| color.argb_str())
}

pub fn merged_ranges(sheet: &Worksheet) -> Vec<String> {
    sheet
        .merge_cells()
        .iter()
        .map(|range| range.range())
        .collect()
}

pub fn file_fingerprint(path: &Path) -> Vec<u8> {
    std::fs::read(path).expect("file readable")
}

pub fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 1e-9,
        "expected {expected}, got {actual}"
    );
}
