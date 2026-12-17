//! Integration tests for legacy configuration compatibility and lazy v2 upgrade.

use std::fs;
use std::path::PathBuf;

use chrono::NaiveDate;
use serde_json::json;
use tempfile::tempdir;
use worklog_lib::constants::holidays::{HOLIDAY_CONFIG_VERSION, LEGACY_HOLIDAY_NAME};
use worklog_lib::error::AppErrorCode;
use worklog_lib::models::employee::EmployeeMapping;
use worklog_lib::models::holiday::{Holiday, HolidayConfig};
use worklog_lib::services::employee_store::{
    load_mappings, save_mappings, EMPLOYEE_MAPPINGS_FILE_NAME,
};
use worklog_lib::services::holiday_store::{
    load_holiday_config, save_holiday_config, HOLIDAY_CONFIG_FILE_NAME,
};

fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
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

#[test]
fn legacy_employee_mappings_json_is_read_without_migration_and_rewritten_as_camel_case_array() {
    let dir = tempdir().unwrap();
    let path = dir.path().join(EMPLOYEE_MAPPINGS_FILE_NAME);
    let legacy = fs::read(fixture_path("employee_mappings_legacy.json")).unwrap();
    fs::write(&path, &legacy).unwrap();

    let loaded = load_mappings(&path).unwrap();
    assert_eq!(
        loaded,
        vec![
            EmployeeMapping {
                short_name: "HungNV".to_string(),
                full_name: "Nguyen Viet Hung".to_string(),
                role: "SE".to_string(),
            },
            EmployeeMapping {
                short_name: "AnhQTV".to_string(),
                full_name: "Tran Quoc Anh".to_string(),
                role: String::new(),
            },
        ]
    );
    // Reading legacy data must not rewrite the file.
    assert_eq!(fs::read(&path).unwrap(), legacy);

    let saved = save_mappings(&path, &loaded).unwrap();
    assert_eq!(saved, loaded);
    assert_eq!(load_mappings(&path).unwrap(), loaded);
    let raw: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    assert!(raw.is_array());
    assert_eq!(raw[0]["shortName"], json!("HungNV"));
    assert_eq!(raw[0]["fullName"], json!("Nguyen Viet Hung"));
    assert_eq!(raw[0]["role"], json!("SE"));
    assert_eq!(raw[1]["role"], json!(""));
}

#[test]
fn corrupt_employee_mappings_json_returns_error_and_is_not_overwritten() {
    let dir = tempdir().unwrap();
    let path = dir.path().join(EMPLOYEE_MAPPINGS_FILE_NAME);
    let corrupt = "{ this is not valid json";
    fs::write(&path, corrupt).unwrap();

    let error = load_mappings(&path).unwrap_err();
    assert_eq!(error.code, AppErrorCode::CONFIG_IO_ERROR);
    assert!(!error.message.trim().is_empty());
    assert_eq!(fs::read_to_string(&path).unwrap(), corrupt);
}

#[test]
fn legacy_holiday_config_v1_dates_only_normalizes_in_memory_and_upgrades_to_v2_on_save() {
    let dir = tempdir().unwrap();
    let path = dir.path().join(HOLIDAY_CONFIG_FILE_NAME);
    let legacy = fs::read(fixture_path("holiday_config_v1.json")).unwrap();
    fs::write(&path, &legacy).unwrap();

    let loaded = load_holiday_config(&path).unwrap();
    assert_eq!(loaded.version, HOLIDAY_CONFIG_VERSION);
    assert_eq!(loaded.version, 2);
    assert_eq!(
        loaded.holidays,
        vec![
            holiday(2026, 11, 3, LEGACY_HOLIDAY_NAME),
            holiday(2026, 11, 23, LEGACY_HOLIDAY_NAME),
        ]
    );
    // Reading must not auto-migrate/rewrite the file.
    assert_eq!(fs::read(&path).unwrap(), legacy);

    let saved = save_holiday_config(&path, &loaded).unwrap();
    assert_eq!(saved, loaded);
    let raw: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(
        raw,
        json!({
            "version": 2,
            "holidays": [
                { "date": "2026-11-03", "name": LEGACY_HOLIDAY_NAME },
                { "date": "2026-11-23", "name": LEGACY_HOLIDAY_NAME }
            ]
        })
    );
    assert_eq!(load_holiday_config(&path).unwrap(), saved);
}

#[test]
fn legacy_holiday_v2_fixture_round_trips_with_names() {
    let dir = tempdir().unwrap();
    let path = dir.path().join(HOLIDAY_CONFIG_FILE_NAME);
    fs::copy(fixture_path("holiday_config_v2.json"), &path).unwrap();

    let loaded = load_holiday_config(&path).unwrap();
    assert_eq!(loaded.version, HOLIDAY_CONFIG_VERSION);
    assert_eq!(loaded.holidays.len(), 2);
    assert_eq!(loaded.holidays[0].date, date(2026, 11, 3));
    assert_eq!(loaded.holidays[1].date, date(2026, 11, 23));
    assert!(loaded.holidays.iter().all(|holiday| !holiday.name.trim().is_empty()));

    let normalized = HolidayConfig {
        version: HOLIDAY_CONFIG_VERSION,
        holidays: loaded.holidays.clone(),
    };
    let saved = save_holiday_config(&path, &normalized).unwrap();
    assert_eq!(saved.holidays, loaded.holidays);
}

#[test]
fn corrupt_holiday_json_returns_error_and_keeps_file_untouched() {
    let dir = tempdir().unwrap();
    let path = dir.path().join(HOLIDAY_CONFIG_FILE_NAME);
    let corrupt = fs::read(fixture_path("holiday_config_corrupt.json")).unwrap();
    fs::write(&path, &corrupt).unwrap();

    let error = load_holiday_config(&path).unwrap_err();
    assert_eq!(error.code, AppErrorCode::HOLIDAY_CONFIG_INVALID);
    assert!(!error.message.trim().is_empty());
    assert_eq!(fs::read(&path).unwrap(), corrupt);

    // Legacy invalid dates are also rejected without overwriting the file.
    let invalid = r#"{"holidays":["2026-02-30"]}"#;
    fs::write(&path, invalid).unwrap();
    let error = load_holiday_config(&path).unwrap_err();
    assert_eq!(error.code, AppErrorCode::HOLIDAY_CONFIG_INVALID);
    assert_eq!(fs::read_to_string(&path).unwrap(), invalid);
}
