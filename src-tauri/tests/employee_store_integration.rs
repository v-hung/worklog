//! Integration tests for employee mapping persistence.

use std::fs;

use tempfile::tempdir;
use worklog_lib::error::AppErrorCode;
use worklog_lib::models::employee::EmployeeMapping;
use worklog_lib::services::employee_store::{
    load_mappings, save_mappings, EMPLOYEE_MAPPINGS_FILE_NAME,
};

fn mapping(short: &str, full: &str, role: &str) -> EmployeeMapping {
    EmployeeMapping {
        short_name: short.to_string(),
        full_name: full.to_string(),
        role: role.to_string(),
    }
}

#[test]
fn save_and_reload_from_temp_dir_preserves_trimmed_values() {
    let dir = tempdir().unwrap();
    let path = dir.path().join(EMPLOYEE_MAPPINGS_FILE_NAME);

    let saved = save_mappings(
        &path,
        &[
            mapping(" HungNV ", " Nguyen Viet Hung ", " SE "),
            mapping("AnhQTV", "Tran Quoc Anh", ""),
        ],
    )
    .unwrap();

    assert_eq!(saved[0], mapping("HungNV", "Nguyen Viet Hung", "SE"));
    assert_eq!(saved[1], mapping("AnhQTV", "Tran Quoc Anh", ""));
    assert_eq!(load_mappings(&path).unwrap(), saved);

    let raw = fs::read_to_string(&path).unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert!(parsed.is_array());
    assert_eq!(parsed[0]["shortName"], "HungNV");
    assert_eq!(parsed[0]["fullName"], "Nguyen Viet Hung");
    assert_eq!(parsed[0]["role"], "SE");
}

#[test]
fn invalid_mapping_returns_details_and_does_not_overwrite_valid_file() {
    let dir = tempdir().unwrap();
    let path = dir.path().join(EMPLOYEE_MAPPINGS_FILE_NAME);
    save_mappings(
        &path,
        &[
            mapping("HungNV", "Nguyen Viet Hung", "SE"),
            mapping("AnhQTV", "Tran Quoc Anh", "QA"),
        ],
    )
    .unwrap();
    let before = fs::read_to_string(&path).unwrap();

    let error = save_mappings(
        &path,
        &[
            mapping("HungNV", "Nguyen Viet Hung", "SE"),
            mapping("hungnv", "Tran Quoc Anh", "QA"),
            mapping("Bad:Name", "", "QA"),
        ],
    )
    .unwrap_err();

    assert_eq!(error.code, AppErrorCode::MAPPING_INVALID);
    let details = error
        .details
        .as_ref()
        .expect("details must be present")
        .as_array()
        .expect("details must be an array");
    assert!(!details.is_empty());
    for item in details {
        assert!(item["index"].is_u64());
        assert!(item["field"].is_string());
        assert!(item["reason"].as_str().is_some_and(|r| !r.is_empty()));
    }
    assert!(details
        .iter()
        .any(|item| item["index"] == 1 && item["field"] == "shortName"));
    assert!(details.iter().any(|item| item["index"] == 2
        && item["field"] == "shortName"
        && item["reason"].as_str().unwrap().contains("ký tự")));
    assert!(details
        .iter()
        .any(|item| item["index"] == 2 && item["field"] == "fullName"));

    assert_eq!(fs::read_to_string(&path).unwrap(), before);
    assert_eq!(load_mappings(&path).unwrap().len(), 2);
}

#[test]
fn save_replaces_previous_entries_entirely() {
    let dir = tempdir().unwrap();
    let path = dir.path().join(EMPLOYEE_MAPPINGS_FILE_NAME);
    save_mappings(
        &path,
        &[
            mapping("HungNV", "Nguyen Viet Hung", "SE"),
            mapping("AnhQTV", "Tran Quoc Anh", "QA"),
        ],
    )
    .unwrap();

    let saved = save_mappings(&path, &[mapping("LanNTT", "Nguyen Thi Lan", "")]).unwrap();
    assert_eq!(saved, vec![mapping("LanNTT", "Nguyen Thi Lan", "")]);
    assert_eq!(load_mappings(&path).unwrap(), saved);
}

#[test]
fn missing_file_returns_empty_and_corrupt_file_is_not_overwritten() {
    let dir = tempdir().unwrap();
    let missing = dir.path().join("missing.json");
    assert!(load_mappings(&missing).unwrap().is_empty());

    let corrupt = dir.path().join(EMPLOYEE_MAPPINGS_FILE_NAME);
    fs::write(&corrupt, "not-json-content").unwrap();
    let error = load_mappings(&corrupt).unwrap_err();
    assert_eq!(error.code, AppErrorCode::CONFIG_IO_ERROR);
    assert_eq!(fs::read_to_string(&corrupt).unwrap(), "not-json-content");
}
