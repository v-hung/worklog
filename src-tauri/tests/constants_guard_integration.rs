//! Guard against hardcoding business strings outside `src-tauri/src/constants/`.
//!
//! Services, Excel writers and command handlers must reference constants for
//! sheet names, Japanese category labels and evaluation status strings.

use std::fs;
use std::path::{Path, PathBuf};

const FORBIDDEN_STRINGS: &[&str] = &[
    "実績稼働時間",
    "実績稼働時間管理表_製造第二課",
    "集計_Dashboard",
    "TimeSheet_",
    "resources/templates",
    "YYYYMMDD",
    "%Y%m%d",
    "主業務",
    "サポート作業",
    "作業待ち",
    "残業",
    "要警戒",
    "要注意",
    "健全",
    "short_name,full_name,role",
    "date,name",
    "employee_mappings.csv",
    "holidays.csv",
    "Ngày lễ",
];

fn collect_rust_files(directory: &Path, out: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(directory)
        .unwrap_or_else(|err| panic!("cannot read directory {}: {err}", directory.display()));
    for entry in entries {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect_rust_files(&path, out);
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

/// Return only production code lines: strip the `#[cfg(test)]` tail and skip
/// full-line comments (doc comments included).
fn production_lines(source: &str) -> Vec<(usize, &str)> {
    let production = match source.find("#[cfg(test)]") {
        Some(index) => &source[..index],
        None => source,
    };
    production
        .lines()
        .enumerate()
        .filter_map(|(index, line)| {
            let trimmed = line.trim_start();
            if trimmed.starts_with("//") {
                None
            } else {
                Some((index + 1, line))
            }
        })
        .collect()
}

#[test]
fn services_and_excel_do_not_hardcode_business_strings() {
    let source_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    for directory in ["services", "excel", "commands"] {
        collect_rust_files(&source_root.join(directory), &mut files);
    }
    assert!(!files.is_empty());

    let mut violations = Vec::new();
    for file in &files {
        let source = fs::read_to_string(file)
            .unwrap_or_else(|err| panic!("cannot read {}: {err}", file.display()));
        for (line_number, line) in production_lines(&source) {
            for forbidden in FORBIDDEN_STRINGS {
                if line.contains(forbidden) {
                    violations.push(format!(
                        "{}:{line_number} hardcodes '{forbidden}': {}",
                        file.display(),
                        line.trim()
                    ));
                }
            }
        }
    }

    assert!(
        violations.is_empty(),
        "business strings must be defined only in constants/:\n{}",
        violations.join("\n")
    );
}

fn looks_like_fixed_cell_ref(value: &str) -> bool {
    let trimmed = value.trim().trim_matches('$');
    let prefix_len = trimmed
        .chars()
        .take_while(|ch| ch.is_ascii_alphabetic())
        .count();
    prefix_len > 0
        && prefix_len < trimmed.chars().count()
        && trimmed
            .chars()
            .skip(prefix_len)
            .all(|ch| ch.is_ascii_digit())
}

/// Detect literal fixed `SUM(A1:A9)` style ranges in source text.
fn contains_fixed_sum_range(line: &str) -> bool {
    let upper = line.to_ascii_uppercase();
    let mut search_from = 0;
    while let Some(relative) = upper[search_from..].find("SUM(") {
        let start = search_from + relative + 4;
        let Some(relative_end) = upper[start..].find(')') else {
            break;
        };
        let end = start + relative_end;
        let inner = &line[start..end];
        if let Some((range_start, range_end)) = inner.split_once(':') {
            if looks_like_fixed_cell_ref(range_start) && looks_like_fixed_cell_ref(range_end) {
                return true;
            }
        }
        search_from = end + 1;
    }
    false
}

#[test]
fn formulas_do_not_use_fixed_sum_ranges_outside_constants() {
    let source_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    for directory in ["services", "excel", "commands"] {
        collect_rust_files(&source_root.join(directory), &mut files);
    }
    assert!(!files.is_empty());

    let mut violations = Vec::new();
    for file in &files {
        let source = fs::read_to_string(file)
            .unwrap_or_else(|err| panic!("cannot read {}: {err}", file.display()));
        for (line_number, line) in production_lines(&source) {
            if contains_fixed_sum_range(line) {
                violations.push(format!(
                    "{}:{line_number} contains a fixed SUM range: {}",
                    file.display(),
                    line.trim()
                ));
            }
        }
    }

    assert!(
        violations.is_empty(),
        "formula SUM ranges must be built dynamically from constants/:\n{}",
        violations.join("\n")
    );
}

#[test]
fn production_services_excel_and_commands_have_no_test_sections_counted() {
    let source_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    for directory in ["services", "excel", "commands"] {
        collect_rust_files(&source_root.join(directory), &mut files);
    }
    // Sanity check: the scanner sees real production code in every scanned layer.
    for directory in ["services", "excel", "commands"] {
        let directory_path = source_root.join(directory);
        let has_production_code = files
            .iter()
            .filter(|path| path.starts_with(&directory_path))
            .any(|path| {
                let source = fs::read_to_string(path).unwrap();
                !production_lines(&source).is_empty()
            });
        assert!(has_production_code, "no production code found in {directory}");
    }
}
