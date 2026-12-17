//! Integration tests for Settings CSV transfer and holiday CRUD persistence.

use std::fs;
use std::path::PathBuf;

use chrono::NaiveDate;
use serde_json::json;
use tempfile::tempdir;
use worklog_lib::constants::holidays::HOLIDAY_CONFIG_VERSION;
use worklog_lib::constants::settings_csv::{CSV_ENCODING_BOM, HOLIDAY_CSV_HEADER, MAPPING_CSV_HEADER};
use worklog_lib::error::AppErrorCode;
use worklog_lib::models::csv_transfer::CsvRowError;
use worklog_lib::models::employee::EmployeeMapping;
use worklog_lib::models::holiday::{Holiday, HolidayConfig};
use worklog_lib::services::employee_store::{
    load_mappings, save_mappings, EMPLOYEE_MAPPINGS_FILE_NAME,
};
use worklog_lib::services::holiday_store::{
    add_holiday, delete_holiday, load_holiday_config, save_holiday_config, update_holiday,
    HOLIDAY_CONFIG_FILE_NAME,
};
use worklog_lib::services::settings_csv::{
    export_holidays_csv, export_mappings_csv, import_holidays_csv, import_mappings_csv,
    parse_mappings_csv,
};

fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

fn mapping(short: &str, full: &str, role: &str) -> EmployeeMapping {
    EmployeeMapping {
        short_name: short.to_string(),
        full_name: full.to_string(),
        role: role.to_string(),
    }
}

fn date(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).unwrap()
}

fn holiday(year: i32, month: u32, day: u32, name: &str) -> Holiday {
    Holiday {
        date: date(year, month, day),
        name: name.to_string(),
    }
}

fn row_errors(error: &worklog_lib::error::AppError) -> Vec<CsvRowError> {
    assert_eq!(error.code, AppErrorCode::CSV_IMPORT_INVALID);
    serde_json::from_value(
        error
            .details
            .clone()
            .expect("CSV_IMPORT_INVALID must carry details"),
    )
    .expect("details must deserialize to CsvRowError[]")
}

#[test]
fn mapping_export_import_round_trips_with_bom_header_and_replaces_store() {
    let dir = tempdir().unwrap();
    let csv_path = dir.path().join("employee_mappings.csv");
    let store_path = dir.path().join(EMPLOYEE_MAPPINGS_FILE_NAME);

    // Pre-existing persisted data must be replaced entirely by a valid import.
    save_mappings(
        &store_path,
        &[mapping("OldUser", "Old User", "SE")],
    )
    .unwrap();

    let mappings = vec![
        mapping("HungNV", "Nguyen, Viet Hung", "SE"),
        mapping("AnhQTV", "Tran \"Quoc\" Anh", ""),
        mapping("MinhNV", "Nguyen\nVan Minh", "Dev"),
    ];
    let exported = export_mappings_csv(&csv_path, &mappings).unwrap();
    assert_eq!(exported.file_name, "employee_mappings.csv");
    assert_eq!(exported.path, csv_path.to_string_lossy().into_owned());

    let bytes = fs::read(&csv_path).unwrap();
    assert_eq!(&bytes[..3], &[0xEF, 0xBB, 0xBF]);
    let text = String::from_utf8(bytes.clone()).unwrap();
    assert!(text.starts_with(&format!("{CSV_ENCODING_BOM}{}", MAPPING_CSV_HEADER.join(","))));

    // Valid quoted/multiline fixture parses through the same pipeline.
    let parsed_fixture =
        parse_mappings_csv(&fs::read(fixture_path("mappings_quoted_special.csv")).unwrap()).unwrap();
    assert_eq!(parsed_fixture.len(), 3);
    assert_eq!(parsed_fixture[0].full_name, "Nguyen, Viet Hung");
    assert_eq!(parsed_fixture[1].full_name, "Tran \"Quoc\" Anh");
    assert_eq!(parsed_fixture[1].role, "");
    assert_eq!(parsed_fixture[2].full_name, "Nguyen\nVan Minh");

    let imported = import_mappings_csv(&csv_path, &store_path).unwrap();
    assert_eq!(imported, mappings);
    assert_eq!(load_mappings(&store_path).unwrap(), mappings);

    let stored: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&store_path).unwrap()).unwrap();
    assert!(stored.is_array());
    assert_eq!(stored.as_array().unwrap().len(), 3);
    assert_eq!(stored[0]["shortName"], json!("HungNV"));
    assert_eq!(stored[1]["role"], json!(""));

    // No temp files remain beside the CSV/store pair.
    let mut names: Vec<String> = fs::read_dir(dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(
        names,
        vec![
            "employee_mappings.csv".to_string(),
            EMPLOYEE_MAPPINGS_FILE_NAME.to_string(),
        ]
    );
}

#[test]
fn holiday_export_import_round_trips_sorts_and_upgrades_store_to_v2() {
    let dir = tempdir().unwrap();
    let csv_path = dir.path().join("holidays.csv");
    let store_path = dir.path().join(HOLIDAY_CONFIG_FILE_NAME);

    // Start from legacy v1 data to prove the import path performs atomic v2 upgrade.
    fs::write(&store_path, r#"{"holidays":["2026-01-01"]}"#).unwrap();

    let holidays = vec![
        holiday(2026, 11, 23, "勤労感謝の日"),
        holiday(2026, 11, 3, "文化の日, lễ"),
    ];
    let exported = export_holidays_csv(&csv_path, &holidays).unwrap();
    assert_eq!(exported.file_name, "holidays.csv");
    let bytes = fs::read(&csv_path).unwrap();
    assert_eq!(&bytes[..3], &[0xEF, 0xBB, 0xBF]);
    let text = String::from_utf8(bytes).unwrap();
    assert!(text.starts_with(&format!("{CSV_ENCODING_BOM}{}", HOLIDAY_CSV_HEADER.join(","))));
    assert!(
        text.find("2026-11-03").unwrap() < text.find("2026-11-23").unwrap(),
        "export sorts holidays by date"
    );

    let imported = import_holidays_csv(&csv_path, &store_path).unwrap();
    assert_eq!(imported.version, HOLIDAY_CONFIG_VERSION);
    assert_eq!(
        imported.holidays,
        vec![
            holiday(2026, 11, 3, "文化の日, lễ"),
            holiday(2026, 11, 23, "勤労感謝の日"),
        ]
    );
    assert_eq!(load_holiday_config(&store_path).unwrap(), imported);

    let raw: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&store_path).unwrap()).unwrap();
    assert_eq!(raw["version"], json!(2));
    assert_eq!(raw["holidays"][0]["date"], json!("2026-11-03"));
    assert_eq!(raw["holidays"][0]["name"], json!("文化の日, lễ"));
}

#[test]
fn import_errors_report_line_column_and_keep_persisted_json_untouched() {
    let dir = tempdir().unwrap();
    let mappings_store = dir.path().join(EMPLOYEE_MAPPINGS_FILE_NAME);
    let holidays_store = dir.path().join(HOLIDAY_CONFIG_FILE_NAME);

    save_mappings(&mappings_store, &[mapping("HungNV", "Nguyen Viet Hung", "SE")]).unwrap();
    let mappings_before = fs::read_to_string(&mappings_store).unwrap();

    for fixture in [
        "mappings_invalid_header.csv",
        "mappings_invalid_required.csv",
        "mappings_invalid_duplicate.csv",
    ] {
        let error = import_mappings_csv(&fixture_path(fixture), &mappings_store).unwrap_err();
        let errors = row_errors(&error);
        assert!(!errors.is_empty(), "{fixture} must report at least one error");
        assert!(errors.iter().all(|row| row.line >= 1));
        assert!(errors.iter().all(|row| !row.reason.trim().is_empty()));
        assert_eq!(
            fs::read_to_string(&mappings_store).unwrap(),
            mappings_before,
            "{fixture} must not modify persisted mappings"
        );
    }

    save_holiday_config(
        &holidays_store,
        &HolidayConfig {
            version: HOLIDAY_CONFIG_VERSION,
            holidays: vec![holiday(2026, 11, 3, "文化の日")],
        },
    )
    .unwrap();
    let holidays_before = fs::read_to_string(&holidays_store).unwrap();

    for fixture in [
        "holidays_invalid_date.csv",
        "holidays_invalid_duplicate.csv",
        "holidays_invalid_name.csv",
    ] {
        let error = import_holidays_csv(&fixture_path(fixture), &holidays_store).unwrap_err();
        let errors = row_errors(&error);
        assert!(!errors.is_empty(), "{fixture} must report at least one error");
        assert!(errors
            .iter()
            .any(|row| row.column.is_some() || row.field.is_some()));
        assert!(errors.iter().all(|row| row.line >= 2));
        assert_eq!(
            fs::read_to_string(&holidays_store).unwrap(),
            holidays_before,
            "{fixture} must not modify persisted holidays"
        );
    }
}

#[test]
fn export_to_existing_target_creates_numbered_suffix_without_overwriting() {
    let dir = tempdir().unwrap();
    let csv_path = dir.path().join("employee_mappings.csv");
    let mappings = vec![mapping("HungNV", "Nguyen Viet Hung", "SE")];

    let first = export_mappings_csv(&csv_path, &mappings).unwrap();
    let first_bytes = fs::read(&csv_path).unwrap();
    let second = export_mappings_csv(&csv_path, &mappings).unwrap();
    let third = export_mappings_csv(&csv_path, &mappings).unwrap();

    assert_eq!(first.file_name, "employee_mappings.csv");
    assert_eq!(second.file_name, "employee_mappings(1).csv");
    assert_eq!(third.file_name, "employee_mappings(2).csv");
    assert_eq!(fs::read(&csv_path).unwrap(), first_bytes);
    assert!(PathBuf::from(&second.path).exists());
    assert!(PathBuf::from(&third.path).exists());
    assert_ne!(second.path, first.path);
    assert_ne!(third.path, second.path);

    let holiday_csv = dir.path().join("holidays.csv");
    let holidays = vec![holiday(2026, 11, 3, "文化の日")];
    let h1 = export_holidays_csv(&holiday_csv, &holidays).unwrap();
    let h2 = export_holidays_csv(&holiday_csv, &holidays).unwrap();
    assert_eq!(h1.file_name, "holidays.csv");
    assert_eq!(h2.file_name, "holidays(1).csv");
    assert_ne!(h1.path, h2.path);
}

#[test]
fn holiday_crud_operations_persist_and_reload_with_validation() {
    let dir = tempdir().unwrap();
    let store_path = dir.path().join(HOLIDAY_CONFIG_FILE_NAME);

    // Add two entries, keep them sorted, and reload.
    let after_add = add_holiday(&store_path, holiday(2026, 11, 23, "勤労感謝の日")).unwrap();
    assert_eq!(after_add.holidays.len(), 1);
    let after_add = add_holiday(&store_path, holiday(2026, 11, 3, "文化の日")).unwrap();
    assert_eq!(
        after_add.holidays,
        vec![
            holiday(2026, 11, 3, "文化の日"),
            holiday(2026, 11, 23, "勤労感謝の日"),
        ]
    );
    assert_eq!(load_holiday_config(&store_path).unwrap(), after_add);

    // Duplicate date is rejected and does not change the file.
    let before = fs::read_to_string(&store_path).unwrap();
    let duplicate = add_holiday(&store_path, holiday(2026, 11, 3, "Trùng")).unwrap_err();
    assert_eq!(duplicate.code, AppErrorCode::HOLIDAY_CONFIG_INVALID);
    assert_eq!(fs::read_to_string(&store_path).unwrap(), before);

    // Update date and name; reload reflects the change.
    let after_update = update_holiday(
        &store_path,
        date(2026, 11, 3),
        holiday(2026, 11, 4, "Ngày lễ mới"),
    )
    .unwrap();
    assert_eq!(
        after_update.holidays,
        vec![
            holiday(2026, 11, 4, "Ngày lễ mới"),
            holiday(2026, 11, 23, "勤労感謝の日"),
        ]
    );
    assert_eq!(load_holiday_config(&store_path).unwrap(), after_update);

    // Delete one entry; reload reflects removal.
    let after_delete = delete_holiday(&store_path, date(2026, 11, 4)).unwrap();
    assert_eq!(
        after_delete.holidays,
        vec![holiday(2026, 11, 23, "勤労感謝の日")]
    );
    assert_eq!(load_holiday_config(&store_path).unwrap(), after_delete);

    // Deleting a missing date is rejected and keeps the file intact.
    let before_delete_missing = fs::read_to_string(&store_path).unwrap();
    let missing = delete_holiday(&store_path, date(2026, 11, 4)).unwrap_err();
    assert_eq!(missing.code, AppErrorCode::HOLIDAY_CONFIG_INVALID);
    assert_eq!(fs::read_to_string(&store_path).unwrap(), before_delete_missing);
}

#[test]
fn invalid_encoding_and_multiline_csv_boundaries_preserve_existing_data() {
    let dir = tempdir().unwrap();
    let mappings_store = dir.path().join(EMPLOYEE_MAPPINGS_FILE_NAME);
    let holidays_store = dir.path().join(HOLIDAY_CONFIG_FILE_NAME);
    save_mappings(
        &mappings_store,
        &[mapping("KeepMe", "Keep Existing", "SE")],
    )
    .unwrap();
    let mappings_before = fs::read_to_string(&mappings_store).unwrap();

    // Invalid UTF-8 bytes must fail at file level (line 0) without touching the store.
    let invalid_utf8 = dir.path().join("invalid_encoding.csv");
    fs::write(&invalid_utf8, [0xFF, 0xFE, b'a', b',', b'b']).unwrap();
    let error = import_mappings_csv(&invalid_utf8, &mappings_store).unwrap_err();
    let errors = row_errors(&error);
    assert!(!errors.is_empty());
    assert!(errors.iter().any(|row| row.line == 0));
    assert_eq!(fs::read_to_string(&mappings_store).unwrap(), mappings_before);

    // Quoted multiline/comma/quote values survive a full import round-trip.
    let special = fixture_path("mappings_quoted_special.csv");
    let imported = import_mappings_csv(&special, &mappings_store).unwrap();
    assert_eq!(imported.len(), 3);
    assert_eq!(imported[0].full_name, "Nguyen, Viet Hung");
    assert_eq!(imported[1].full_name, "Tran \"Quoc\" Anh");
    assert_eq!(imported[2].full_name, "Nguyen\nVan Minh");
    assert_eq!(load_mappings(&mappings_store).unwrap(), imported);

    // Invalid holiday CSV leaves existing v2 data untouched byte-for-byte.
    save_holiday_config(
        &holidays_store,
        &HolidayConfig {
            version: HOLIDAY_CONFIG_VERSION,
            holidays: vec![holiday(2026, 11, 3, "文化の日")],
        },
    )
    .unwrap();
    let holidays_before = fs::read_to_string(&holidays_store).unwrap();
    let invalid_holiday_utf8 = dir.path().join("invalid_holidays_encoding.csv");
    fs::write(&invalid_holiday_utf8, [0xC3, 0x28, b',', b'x']).unwrap();
    let error = import_holidays_csv(&invalid_holiday_utf8, &holidays_store).unwrap_err();
    let errors = row_errors(&error);
    assert!(!errors.is_empty());
    assert!(errors.iter().any(|row| row.line == 0));
    assert_eq!(fs::read_to_string(&holidays_store).unwrap(), holidays_before);
}
