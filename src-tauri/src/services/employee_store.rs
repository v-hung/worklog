//! Persistent employee mapping store (`employee_mappings.json`).

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use serde_json::{json, Value};

use crate::constants::sheets::{INVALID_SHEET_NAME_CHARS, MAX_EMPLOYEE_SHORT_NAME_LEN};
use crate::error::{AppError, AppErrorCode};
use crate::models::employee::EmployeeMapping;
use crate::services::atomic_file::write_json_atomic;

/// File name used to persist employee mappings inside the app config dir.
pub const EMPLOYEE_MAPPINGS_FILE_NAME: &str = "employee_mappings.json";

/// One field-level mapping validation problem shared by Save and CSV transfer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MappingFieldIssue {
    pub field: &'static str,
    pub reason: String,
}

/// Shared field validation rules for a single mapping row (trim, required
/// names, sheet-name length/characters, surrounding single quotes). Uniqueness
/// is tracked separately so callers can report record-index or CSV-line refs.
pub fn validate_mapping_fields(short_name: &str, full_name: &str) -> Vec<MappingFieldIssue> {
    let short_name = short_name.trim();
    let full_name = full_name.trim();
    let mut issues = Vec::new();

    if short_name.is_empty() {
        issues.push(MappingFieldIssue {
            field: "shortName",
            reason: "Tên viết tắt không được để trống.".to_string(),
        });
    } else {
        if short_name.chars().count() > MAX_EMPLOYEE_SHORT_NAME_LEN {
            issues.push(MappingFieldIssue {
                field: "shortName",
                reason: format!(
                    "Tên viết tắt vượt quá {MAX_EMPLOYEE_SHORT_NAME_LEN} ký tự cho phép của tên sheet."
                ),
            });
        }
        if short_name
            .chars()
            .any(|ch| INVALID_SHEET_NAME_CHARS.contains(&ch))
        {
            issues.push(MappingFieldIssue {
                field: "shortName",
                reason:
                    "Tên viết tắt chứa ký tự không hợp lệ cho tên sheet (\\ / ? * [ ] :).".to_string(),
            });
        }
        if short_name.starts_with('\'') || short_name.ends_with('\'') {
            issues.push(MappingFieldIssue {
                field: "shortName",
                reason:
                    "Tên viết tắt không được bắt đầu hoặc kết thúc bằng dấu nháy đơn.".to_string(),
            });
        }
    }

    if full_name.is_empty() {
        issues.push(MappingFieldIssue {
            field: "fullName",
            reason: "Tên thật không được để trống.".to_string(),
        });
    }

    issues
}

/// Case-insensitive uniqueness key for `short_name`.
pub fn short_name_key(short_name: &str) -> String {
    short_name.trim().to_lowercase()
}

/// Shared duplicate-short-name message parameterized by the original label
/// (`bản ghi N` for Save API, `dòng N` for CSV import).
pub fn duplicate_short_name_reason(original_label: &str) -> String {
    format!("Tên viết tắt bị trùng với {original_label} (không phân biệt hoa thường).")
}

/// Normalize (trim) and validate the whole mapping list.
///
/// Returns the normalized list or `MAPPING_INVALID` whose `details` is an
/// array of `{ index, field, reason }` objects describing every violation.
pub fn validate_mappings(mappings: &[EmployeeMapping]) -> Result<Vec<EmployeeMapping>, AppError> {
    let normalized: Vec<EmployeeMapping> = mappings
        .iter()
        .map(|mapping| EmployeeMapping {
            short_name: mapping.short_name.trim().to_string(),
            full_name: mapping.full_name.trim().to_string(),
            role: mapping.role.trim().to_string(),
        })
        .collect();

    let mut errors: Vec<Value> = Vec::new();
    let mut seen_short_names: HashMap<String, usize> = HashMap::new();

    for (index, mapping) in normalized.iter().enumerate() {
        for issue in validate_mapping_fields(&mapping.short_name, &mapping.full_name) {
            errors.push(validation_error(index, issue.field, issue.reason));
        }
        if !mapping.short_name.is_empty() {
            let key = short_name_key(&mapping.short_name);
            if let Some(first_index) = seen_short_names.get(&key) {
                errors.push(validation_error(
                    index,
                    "shortName",
                    duplicate_short_name_reason(&format!("bản ghi {}", first_index + 1)),
                ));
            } else {
                seen_short_names.insert(key, index);
            }
        }
    }

    if errors.is_empty() {
        Ok(normalized)
    } else {
        Err(AppError::with_details(
            AppErrorCode::MappingInvalid,
            "Danh sách ánh xạ nhân sự không hợp lệ.",
            Value::Array(errors),
        ))
    }
}

fn validation_error(index: usize, field: &str, reason: impl Into<String>) -> Value {
    json!({
        "index": index,
        "field": field,
        "reason": reason.into(),
    })
}

/// Load mappings from `path`. A missing file yields an empty list; a corrupt
/// or unreadable file yields `CONFIG_IO_ERROR` without overwriting it.
pub fn load_mappings(path: &Path) -> Result<Vec<EmployeeMapping>, AppError> {
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => {
            return Err(AppError::new(
                AppErrorCode::ConfigIoError,
                format!(
                    "Không thể đọc tệp ánh xạ nhân sự {}: {err}",
                    path.display()
                ),
            ));
        }
    };

    let parsed: Vec<EmployeeMapping> = serde_json::from_str(&content).map_err(|err| {
        AppError::new(
            AppErrorCode::ConfigIoError,
            format!(
                "Tệp ánh xạ nhân sự {} không đúng định dạng JSON: {err}",
                path.display()
            ),
        )
    })?;

    Ok(parsed
        .into_iter()
        .map(|mapping| EmployeeMapping {
            short_name: mapping.short_name.trim().to_string(),
            full_name: mapping.full_name.trim().to_string(),
            role: mapping.role.trim().to_string(),
        })
        .collect())
}

/// Validate and atomically save mappings, returning the normalized list.
pub fn save_mappings(
    path: &Path,
    mappings: &[EmployeeMapping],
) -> Result<Vec<EmployeeMapping>, AppError> {
    let normalized = validate_mappings(mappings)?;
    write_json_atomic(path, &normalized, AppErrorCode::ConfigIoError)?;
    Ok(normalized)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn mapping(short: &str, full: &str, role: &str) -> EmployeeMapping {
        EmployeeMapping {
            short_name: short.to_string(),
            full_name: full.to_string(),
            role: role.to_string(),
        }
    }

    fn field_errors(error: &AppError) -> &Vec<Value> {
        assert_eq!(error.code, AppErrorCode::MAPPING_INVALID);
        error
            .details
            .as_ref()
            .and_then(Value::as_array)
            .expect("details must be an array of field errors")
    }

    #[test]
    fn missing_file_returns_empty_list() {
        let dir = tempdir().unwrap();
        let path = dir.path().join(EMPLOYEE_MAPPINGS_FILE_NAME);
        assert_eq!(load_mappings(&path).unwrap(), Vec::<EmployeeMapping>::new());
    }

    #[test]
    fn save_trims_fields_and_round_trips() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("nested").join(EMPLOYEE_MAPPINGS_FILE_NAME);
        let saved = save_mappings(
            &path,
            &[
                mapping("  HungNV  ", "  Nguyen Viet Hung ", "  SE "),
                mapping("AnhQTV", "Tran Quoc Anh", "   "),
            ],
        )
        .unwrap();
        assert_eq!(
            saved,
            vec![
                mapping("HungNV", "Nguyen Viet Hung", "SE"),
                mapping("AnhQTV", "Tran Quoc Anh", ""),
            ]
        );
        let loaded = load_mappings(&path).unwrap();
        assert_eq!(loaded, saved);
        assert_eq!(loaded[1].role, "");
    }

    #[test]
    fn rejects_empty_fields_duplicate_short_names_and_invalid_sheet_characters() {
        let error = validate_mappings(&[
            mapping("   ", "Nguyen Van A", "SE"),
            mapping("HungNV", "   ", "SE"),
            mapping("Dup", "User 1", "SE"),
            mapping(" dup ", "User 2", "SE"),
            mapping("Bad/Name", "User 3", "SE"),
            mapping("Bad*Name", "User 4", "SE"),
            mapping("'Quoted", "User 5", "SE"),
            mapping("Trailing'", "User 6", "SE"),
        ])
        .unwrap_err();
        let errors = field_errors(&error);
        let index_fields: Vec<(u64, &str)> = errors
            .iter()
            .map(|error| {
                (
                    error["index"].as_u64().unwrap(),
                    error["field"].as_str().unwrap(),
                )
            })
            .collect();
        assert!(index_fields.contains(&(0, "shortName")));
        assert!(index_fields.contains(&(1, "fullName")));
        assert!(index_fields.contains(&(3, "shortName")));
        assert!(index_fields.contains(&(4, "shortName")));
        assert!(index_fields.contains(&(5, "shortName")));
        assert!(index_fields.contains(&(6, "shortName")));
        assert!(index_fields.contains(&(7, "shortName")));
        for error in errors {
            assert!(error["reason"].as_str().unwrap().trim().len() > 0);
        }
    }

    #[test]
    fn rejects_short_name_longer_than_sheet_limit() {
        let ok_max = "A".repeat(MAX_EMPLOYEE_SHORT_NAME_LEN);
        assert!(validate_mappings(&[mapping(&ok_max, "User", "")]).is_ok());

        let too_long = "A".repeat(MAX_EMPLOYEE_SHORT_NAME_LEN + 1);
        let error = validate_mappings(&[mapping(&too_long, "User", "")]).unwrap_err();
        let errors = field_errors(&error);
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0]["index"], 0);
        assert_eq!(errors[0]["field"], "shortName");
    }

    #[test]
    fn empty_role_is_valid() {
        let normalized = validate_mappings(&[mapping("AnhQTV", "Tran Quoc Anh", "")]).unwrap();
        assert_eq!(normalized[0].role, "");
    }

    #[test]
    fn invalid_save_does_not_overwrite_existing_file() {
        let dir = tempdir().unwrap();
        let path = dir.path().join(EMPLOYEE_MAPPINGS_FILE_NAME);
        let valid = vec![mapping("HungNV", "Nguyen Viet Hung", "SE")];
        save_mappings(&path, &valid).unwrap();
        let original = fs::read_to_string(&path).unwrap();

        let error = save_mappings(&path, &[mapping("", "Nguyen Van A", "SE")]).unwrap_err();
        assert_eq!(error.code, AppErrorCode::MAPPING_INVALID);
        assert_eq!(fs::read_to_string(&path).unwrap(), original);
    }

    #[test]
    fn corrupt_file_returns_config_io_error_and_is_not_overwritten() {
        let dir = tempdir().unwrap();
        let path = dir.path().join(EMPLOYEE_MAPPINGS_FILE_NAME);
        fs::write(&path, "{ not valid json").unwrap();

        let error = load_mappings(&path).unwrap_err();
        assert_eq!(error.code, AppErrorCode::CONFIG_IO_ERROR);
        assert!(!error.message.trim().is_empty());
        assert_eq!(fs::read_to_string(&path).unwrap(), "{ not valid json");
    }

    #[test]
    fn save_leaves_no_temporary_files_behind() {
        let dir = tempdir().unwrap();
        let path = dir.path().join(EMPLOYEE_MAPPINGS_FILE_NAME);
        save_mappings(&path, &[mapping("HungNV", "Nguyen Viet Hung", "SE")]).unwrap();
        let entries: Vec<String> = fs::read_dir(dir.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(entries, vec![EMPLOYEE_MAPPINGS_FILE_NAME.to_string()]);
    }

    #[test]
    fn shared_validation_covers_every_forbidden_sheet_character_and_boundaries() {
        // Boundary length is accepted.
        let ok_max = "A".repeat(MAX_EMPLOYEE_SHORT_NAME_LEN);
        assert!(validate_mappings(&[mapping(&ok_max, "User", "")]).is_ok());

        // Every character forbidden in Excel sheet names is rejected.
        for bad_char in INVALID_SHEET_NAME_CHARS {
            let short = format!("Bad{bad_char}Name");
            let error = validate_mappings(&[mapping(&short, "User", "")]).unwrap_err();
            assert_eq!(error.code, AppErrorCode::MAPPING_INVALID);
            let errors = field_errors(&error);
            assert!(
                errors
                    .iter()
                    .any(|item| item["index"] == 0 && item["field"] == "shortName"),
                "short name '{short}' must be rejected"
            );
        }

        // Leading and trailing single quotes are rejected.
        for short in ["'Leading", "Trailing'", "'Both'"] {
            let error = validate_mappings(&[mapping(short, "User", "")]).unwrap_err();
            let errors = field_errors(&error);
            assert!(errors
                .iter()
                .any(|item| item["field"] == "shortName"));
        }

        // Explicit whitespace-only values are trimmed before validation.
        let error =
            validate_mappings(&[mapping("  ", "  ", "  ")]).unwrap_err();
        let errors = field_errors(&error);
        assert!(errors.iter().any(|item| item["field"] == "shortName"));
        assert!(errors.iter().any(|item| item["field"] == "fullName"));
        assert!(!errors.iter().any(|item| item["field"] == "role"));
    }

    #[test]
    fn save_replaces_the_entire_list_atomically_and_round_trips() {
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

        let replaced =
            save_mappings(&path, &[mapping("LanNTT", "Nguyen Thi Lan", "")]).unwrap();
        assert_eq!(
            replaced,
            vec![mapping("LanNTT", "Nguyen Thi Lan", "")]
        );
        assert_eq!(load_mappings(&path).unwrap(), replaced);

        let raw: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(
            raw,
            json!([
                { "shortName": "LanNTT", "fullName": "Nguyen Thi Lan", "role": "" }
            ])
        );
        let entries: Vec<String> = fs::read_dir(dir.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(entries, vec![EMPLOYEE_MAPPINGS_FILE_NAME.to_string()]);
    }
}
