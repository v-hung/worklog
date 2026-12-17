//! Phase 1 fixture sanity tests for the Excel template fixtures.

use std::fs;
use std::path::{Path, PathBuf};

use worklog_lib::constants::export::TEMPLATE_FILE_NAME;
use worklog_lib::constants::sheets::{SHEET_SUMMARY, SHEET_TIMESHEET_TEMPLATE};

const TEMPLATE_STANDARD_FNV1A64: u64 = 0xbae4_f0c8_1f5b_a495;
const RESOURCE_TEMPLATE_FNV1A64: u64 = 0xbae4_f0c8_1f5b_a495;

fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn fixture_path(name: &str) -> PathBuf {
    manifest_dir().join("tests").join("fixtures").join(name)
}

fn resource_template_path() -> PathBuf {
    manifest_dir()
        .join("resources")
        .join("templates")
        .join(TEMPLATE_FILE_NAME)
}

fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn file_hash(path: &Path) -> (u64, usize) {
    let bytes = fs::read(path).unwrap_or_else(|err| panic!("read {}: {err}", path.display()));
    (fnv1a64(&bytes), bytes.len())
}

#[test]
fn templates_exist_and_initial_hashes_match() {
    let resource = resource_template_path();
    let standard = fixture_path("template_standard.xlsx");

    assert!(resource.is_file(), "resource template must exist: {}", resource.display());
    assert!(standard.is_file(), "standard fixture must exist: {}", standard.display());

    let (resource_hash, resource_len) = file_hash(&resource);
    let (standard_hash, standard_len) = file_hash(&standard);

    assert!(
        resource_len > 0,
        "resource template must not be empty"
    );
    assert_eq!(
        resource_hash, RESOURCE_TEMPLATE_FNV1A64,
        "resource template hash changed unexpectedly"
    );
    assert_eq!(
        standard_hash, TEMPLATE_STANDARD_FNV1A64,
        "template_standard fixture hash changed unexpectedly"
    );
    assert_eq!(
        resource_len, standard_len,
        "standard fixture should mirror the resource template"
    );
}

#[test]
fn legacy_template_is_readable_and_contains_fixed_sum_ranges() {
    let legacy = fixture_path("template_legacy_formulas.xlsx");
    assert!(
        legacy.is_file(),
        "legacy formula fixture must exist: {}",
        legacy.display()
    );

    let workbook = umya_spreadsheet::reader::xlsx::read(&legacy)
        .expect("legacy template fixture must be a readable xlsx");

    assert!(
        workbook.sheet_by_name(SHEET_SUMMARY).is_ok(),
        "legacy template must contain the summary sheet"
    );
    assert!(
        workbook.sheet_by_name(SHEET_TIMESHEET_TEMPLATE).is_ok(),
        "legacy template must contain the sample timesheet sheet"
    );

    let summary = workbook.sheet_by_name(SHEET_SUMMARY).unwrap();
    let summary_total_formula = summary
        .cell("D10")
        .map(|cell| cell.formula().to_string())
        .unwrap_or_default();
    assert_eq!(
        summary_total_formula, "SUM(D9:D28)",
        "legacy summary fixture must keep the fixed SUM(D9:D28) range"
    );

    let timesheet = workbook.sheet_by_name(SHEET_TIMESHEET_TEMPLATE).unwrap();
    let timesheet_total_formula = timesheet
        .cell("D11")
        .map(|cell| cell.formula().to_string())
        .unwrap_or_default();
    assert_eq!(
        timesheet_total_formula, "SUM(D6:D28)",
        "legacy timesheet fixture must keep the fixed SUM(D6:D28) range"
    );
}
