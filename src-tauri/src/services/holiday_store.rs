//! Persistent holiday configuration store (`holiday_config.json`).

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use chrono::NaiveDate;
use serde_json::{json, Value};

use crate::constants::holidays::HOLIDAY_CONFIG_VERSION;
use crate::error::{AppError, AppErrorCode};
use crate::models::holiday::{Holiday, HolidayConfig};
use crate::services::atomic_file::write_json_atomic;

/// File name used to persist holidays inside the app config dir.
pub const HOLIDAY_CONFIG_FILE_NAME: &str = "holiday_config.json";

fn holiday_error(message: impl Into<String>) -> AppError {
    AppError::new(AppErrorCode::HolidayConfigInvalid, message)
}

/// Validate, trim and sort holiday entries, rejecting empty names and
/// duplicate dates. Used by Save, Import/Export CSV and the store itself so
/// every entry point shares the same rules.
pub fn validate_holidays(holidays: &[Holiday]) -> Result<Vec<Holiday>, AppError> {
    let mut normalized: Vec<Holiday> = Vec::with_capacity(holidays.len());
    let mut seen: HashMap<NaiveDate, usize> = HashMap::new();
    let mut errors: Vec<Value> = Vec::new();

    for (index, entry) in holidays.iter().enumerate() {
        let name = entry.name.trim().to_string();
        if name.is_empty() {
            errors.push(json!({
                "index": index,
                "field": "name",
                "reason": "Tên ngày lễ không được để trống.",
            }));
        }
        if let Some(first_index) = seen.get(&entry.date) {
            errors.push(json!({
                "index": index,
                "field": "date",
                "reason": format!(
                    "Ngày {} bị trùng với bản ghi {}.",
                    entry.date,
                    first_index + 1
                ),
            }));
        } else {
            seen.insert(entry.date, index);
        }
        normalized.push(Holiday {
            date: entry.date,
            name,
        });
    }

    if errors.is_empty() {
        normalized.sort_by_key(|entry| entry.date);
        Ok(normalized)
    } else {
        Err(AppError::with_details(
            AppErrorCode::HolidayConfigInvalid,
            "Cấu hình ngày lễ không hợp lệ.",
            Value::Array(errors),
        ))
    }
}

/// Load and normalize the holiday configuration.
///
/// A missing file yields an empty canonical v2 list. Legacy v1 dates-only
/// files are normalized in memory without rewriting the file. A corrupt file
/// or an invalid entry yields `HOLIDAY_CONFIG_INVALID` without overwriting.
pub fn load_holiday_config(path: &Path) -> Result<HolidayConfig, AppError> {
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            return Ok(HolidayConfig::empty())
        }
        Err(err) => {
            return Err(AppError::new(
                AppErrorCode::ConfigIoError,
                format!(
                    "Không thể đọc tệp cấu hình ngày lễ {}: {err}",
                    path.display()
                ),
            ))
        }
    };

    let parsed: HolidayConfig = serde_json::from_str(&content).map_err(|err| {
        holiday_error(format!(
            "Tệp cấu hình ngày lễ {} không hợp lệ: {err}",
            path.display()
        ))
    })?;
    let normalized = validate_holidays(&parsed.holidays)?;

    Ok(HolidayConfig {
        version: HOLIDAY_CONFIG_VERSION,
        holidays: normalized,
    })
}

/// Validate (normalize sort/unique) and atomically save the holiday config as v2.
pub fn save_holiday_config(
    path: &Path,
    config: &HolidayConfig,
) -> Result<HolidayConfig, AppError> {
    let normalized = validate_holidays(&config.holidays)?;
    let canonical = HolidayConfig {
        version: HOLIDAY_CONFIG_VERSION,
        holidays: normalized,
    };
    write_json_atomic(path, &canonical, AppErrorCode::ConfigIoError)?;
    Ok(canonical)
}

/// Add a holiday entry if its date is not already present, then persist.
pub fn add_holiday(path: &Path, holiday: Holiday) -> Result<HolidayConfig, AppError> {
    let current = load_holiday_config(path)?;
    let validated = validate_holidays(std::slice::from_ref(&holiday))?;
    let new_entry = validated
        .into_iter()
        .next()
        .ok_or_else(|| holiday_error("Dữ liệu ngày lễ không hợp lệ."))?;
    if current
        .holidays
        .iter()
        .any(|existing| existing.date == new_entry.date)
    {
        return Err(holiday_error(format!(
            "Ngày {} đã có trong danh sách ngày lễ.",
            new_entry.date
        )));
    }
    let mut holidays = current.holidays;
    holidays.push(new_entry);
    save_holiday_config(
        path,
        &HolidayConfig {
            version: HOLIDAY_CONFIG_VERSION,
            holidays,
        },
    )
}

/// Replace the entry whose date equals `original_date`, validating collisions.
pub fn update_holiday(
    path: &Path,
    original_date: NaiveDate,
    holiday: Holiday,
) -> Result<HolidayConfig, AppError> {
    let current = load_holiday_config(path)?;
    let validated = validate_holidays(std::slice::from_ref(&holiday))?;
    let new_entry = validated
        .into_iter()
        .next()
        .ok_or_else(|| holiday_error("Dữ liệu ngày lễ không hợp lệ."))?;
    let position = current
        .holidays
        .iter()
        .position(|existing| existing.date == original_date)
        .ok_or_else(|| {
            holiday_error(format!(
                "Không tìm thấy ngày lễ {} để cập nhật.",
                original_date
            ))
        })?;
    if new_entry.date != original_date
        && current
            .holidays
            .iter()
            .enumerate()
            .any(|(index, existing)| index != position && existing.date == new_entry.date)
    {
        return Err(holiday_error(format!(
            "Ngày {} đã có trong danh sách ngày lễ.",
            new_entry.date
        )));
    }
    let mut holidays = current.holidays;
    holidays[position] = new_entry;
    save_holiday_config(
        path,
        &HolidayConfig {
            version: HOLIDAY_CONFIG_VERSION,
            holidays,
        },
    )
}

/// Remove the entry with the given date, rejecting missing dates.
pub fn delete_holiday(path: &Path, date: NaiveDate) -> Result<HolidayConfig, AppError> {
    let current = load_holiday_config(path)?;
    let mut holidays = current.holidays;
    let position = holidays
        .iter()
        .position(|existing| existing.date == date)
        .ok_or_else(|| holiday_error(format!("Không tìm thấy ngày lễ {} để xóa.", date)))?;
    holidays.remove(position);
    save_holiday_config(
        path,
        &HolidayConfig {
            version: HOLIDAY_CONFIG_VERSION,
            holidays,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::holidays::{HOLIDAY_CONFIG_VERSION, LEGACY_HOLIDAY_NAME};
    use crate::models::holiday::Holiday;
    use chrono::NaiveDate;
    use serde_json::json;
    use tempfile::tempdir;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    fn holiday(date: NaiveDate, name: &str) -> Holiday {
        Holiday {
            date,
            name: name.to_string(),
        }
    }

    fn config(holidays: Vec<Holiday>) -> HolidayConfig {
        HolidayConfig {
            version: HOLIDAY_CONFIG_VERSION,
            holidays,
        }
    }

    fn dir_entries(dir: &Path) -> Vec<String> {
        let mut entries: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        entries.sort();
        entries
    }

    #[test]
    fn missing_file_returns_empty_holidays_v2() {
        let dir = tempdir().unwrap();
        let loaded = load_holiday_config(&dir.path().join(HOLIDAY_CONFIG_FILE_NAME)).unwrap();
        assert_eq!(loaded.version, HOLIDAY_CONFIG_VERSION);
        assert!(loaded.holidays.is_empty());
    }

    #[test]
    fn legacy_v1_dates_only_maps_to_default_name_sorts_dedups_and_does_not_rewrite() {
        let dir = tempdir().unwrap();
        let path = dir.path().join(HOLIDAY_CONFIG_FILE_NAME);
        let original = r#"{"holidays":["2026-11-23","2026-11-03","2026-11-23"]}"#;
        fs::write(&path, original).unwrap();

        let loaded = load_holiday_config(&path).unwrap();
        assert_eq!(loaded.version, HOLIDAY_CONFIG_VERSION);
        assert_eq!(
            loaded.holidays,
            vec![
                holiday(date(2026, 11, 3), LEGACY_HOLIDAY_NAME),
                holiday(date(2026, 11, 23), LEGACY_HOLIDAY_NAME),
            ]
        );
        // Loading legacy data is read-only until the next save/CRUD/import.
        assert_eq!(fs::read_to_string(&path).unwrap(), original);
    }

    #[test]
    fn v2_round_trips_with_names_and_version() {
        let dir = tempdir().unwrap();
        let path = dir.path().join(HOLIDAY_CONFIG_FILE_NAME);
        fs::write(
            &path,
            r#"{
              "version": 2,
              "holidays": [
                { "date": "2026-11-03", "name": "文化の日" },
                { "date": "2026-11-23", "name": "勤労感謝の日" }
              ]
            }"#,
        )
        .unwrap();

        let loaded = load_holiday_config(&path).unwrap();
        assert_eq!(
            loaded,
            config(vec![
                holiday(date(2026, 11, 3), "文化の日"),
                holiday(date(2026, 11, 23), "勤労感謝の日"),
            ])
        );

        let saved = save_holiday_config(&path, &loaded).unwrap();
        assert_eq!(saved, loaded);
        assert_eq!(load_holiday_config(&path).unwrap(), loaded);
        let raw: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(raw["version"], json!(2));
        assert_eq!(raw["holidays"][0]["date"], json!("2026-11-03"));
        assert_eq!(raw["holidays"][0]["name"], json!("文化の日"));
    }

    #[test]
    fn save_sorts_validates_and_writes_v2_atomically_without_temp_files() {
        let dir = tempdir().unwrap();
        let path = dir.path().join(HOLIDAY_CONFIG_FILE_NAME);
        let saved = save_holiday_config(
            &path,
            &config(vec![
                holiday(date(2026, 11, 23), "勤労感謝の日"),
                holiday(date(2026, 11, 3), "文化の日"),
            ]),
        )
        .unwrap();
        assert_eq!(
            saved.holidays,
            vec![
                holiday(date(2026, 11, 3), "文化の日"),
                holiday(date(2026, 11, 23), "勤労感謝の日"),
            ]
        );
        assert_eq!(load_holiday_config(&path).unwrap(), saved);
        let raw: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(
            raw,
            json!({
                "version": 2,
                "holidays": [
                    { "date": "2026-11-03", "name": "文化の日" },
                    { "date": "2026-11-23", "name": "勤労感謝の日" }
                ]
            })
        );
        assert_eq!(dir_entries(dir.path()), vec![HOLIDAY_CONFIG_FILE_NAME.to_string()]);

        let original = fs::read_to_string(&path).unwrap();
        let duplicate = save_holiday_config(
            &path,
            &config(vec![
                holiday(date(2026, 11, 3), "A"),
                holiday(date(2026, 11, 3), "B"),
            ]),
        )
        .unwrap_err();
        assert_eq!(duplicate.code, AppErrorCode::HOLIDAY_CONFIG_INVALID);
        assert_eq!(fs::read_to_string(&path).unwrap(), original);

        let empty_name = save_holiday_config(
            &path,
            &config(vec![holiday(date(2026, 11, 4), "   ")]),
        )
        .unwrap_err();
        assert_eq!(empty_name.code, AppErrorCode::HOLIDAY_CONFIG_INVALID);
        assert_eq!(fs::read_to_string(&path).unwrap(), original);
        assert_eq!(dir_entries(dir.path()), vec![HOLIDAY_CONFIG_FILE_NAME.to_string()]);
    }

    #[test]
    fn crud_add_rejects_duplicate_date_and_persists_atomically() {
        let dir = tempdir().unwrap();
        let path = dir.path().join(HOLIDAY_CONFIG_FILE_NAME);

        let added = add_holiday(&path, holiday(date(2026, 11, 3), "文化の日")).unwrap();
        assert_eq!(added.holidays, vec![holiday(date(2026, 11, 3), "文化の日")]);
        assert_eq!(load_holiday_config(&path).unwrap(), added);

        let before = fs::read_to_string(&path).unwrap();
        let duplicate = add_holiday(&path, holiday(date(2026, 11, 3), "Trùng")).unwrap_err();
        assert_eq!(duplicate.code, AppErrorCode::HOLIDAY_CONFIG_INVALID);
        assert_eq!(fs::read_to_string(&path).unwrap(), before);

        let empty_name = add_holiday(&path, holiday(date(2026, 11, 4), "  ")).unwrap_err();
        assert_eq!(empty_name.code, AppErrorCode::HOLIDAY_CONFIG_INVALID);
        assert_eq!(fs::read_to_string(&path).unwrap(), before);
        assert_eq!(dir_entries(dir.path()), vec![HOLIDAY_CONFIG_FILE_NAME.to_string()]);
    }

    #[test]
    fn crud_update_changes_date_and_name_and_rejects_collisions_or_missing_original() {
        let dir = tempdir().unwrap();
        let path = dir.path().join(HOLIDAY_CONFIG_FILE_NAME);
        save_holiday_config(
            &path,
            &config(vec![
                holiday(date(2026, 11, 3), "文化の日"),
                holiday(date(2026, 11, 23), "勤労感謝の日"),
            ]),
        )
        .unwrap();
        let before = fs::read_to_string(&path).unwrap();

        let updated = update_holiday(
            &path,
            date(2026, 11, 3),
            holiday(date(2026, 11, 4), "Ngày mới"),
        )
        .unwrap();
        assert_eq!(
            updated.holidays,
            vec![
                holiday(date(2026, 11, 4), "Ngày mới"),
                holiday(date(2026, 11, 23), "勤労感謝の日"),
            ]
        );
        assert_eq!(load_holiday_config(&path).unwrap(), updated);

        let after_update = fs::read_to_string(&path).unwrap();
        let collision = update_holiday(
            &path,
            date(2026, 11, 4),
            holiday(date(2026, 11, 23), "Trùng"),
        )
        .unwrap_err();
        assert_eq!(collision.code, AppErrorCode::HOLIDAY_CONFIG_INVALID);
        assert_eq!(fs::read_to_string(&path).unwrap(), after_update);

        let missing =
            update_holiday(&path, date(2026, 12, 1), holiday(date(2026, 12, 2), "Không có"))
                .unwrap_err();
        assert_eq!(missing.code, AppErrorCode::HOLIDAY_CONFIG_INVALID);
        assert_eq!(fs::read_to_string(&path).unwrap(), after_update);

        let empty_name =
            update_holiday(&path, date(2026, 11, 4), holiday(date(2026, 11, 4), " "))
                .unwrap_err();
        assert_eq!(empty_name.code, AppErrorCode::HOLIDAY_CONFIG_INVALID);
        assert_eq!(fs::read_to_string(&path).unwrap(), after_update);
        assert_eq!(dir_entries(dir.path()), vec![HOLIDAY_CONFIG_FILE_NAME.to_string()]);
        let _ = before;
    }

    #[test]
    fn crud_delete_removes_entry_and_rejects_missing_date() {
        let dir = tempdir().unwrap();
        let path = dir.path().join(HOLIDAY_CONFIG_FILE_NAME);
        save_holiday_config(
            &path,
            &config(vec![
                holiday(date(2026, 11, 3), "文化の日"),
                holiday(date(2026, 11, 23), "勤労感謝の日"),
            ]),
        )
        .unwrap();

        let deleted = delete_holiday(&path, date(2026, 11, 3)).unwrap();
        assert_eq!(
            deleted.holidays,
            vec![holiday(date(2026, 11, 23), "勤労感謝の日")]
        );
        assert_eq!(load_holiday_config(&path).unwrap(), deleted);

        let before = fs::read_to_string(&path).unwrap();
        let missing = delete_holiday(&path, date(2026, 11, 3)).unwrap_err();
        assert_eq!(missing.code, AppErrorCode::HOLIDAY_CONFIG_INVALID);
        assert_eq!(fs::read_to_string(&path).unwrap(), before);
        assert_eq!(dir_entries(dir.path()), vec![HOLIDAY_CONFIG_FILE_NAME.to_string()]);
    }

    #[test]
    fn legacy_v1_invalid_date_returns_error_and_is_not_overwritten() {
        let dir = tempdir().unwrap();
        let path = dir.path().join(HOLIDAY_CONFIG_FILE_NAME);
        let original = r#"{"holidays":["2026-02-30"]}"#;
        fs::write(&path, original).unwrap();
        let error = load_holiday_config(&path).unwrap_err();
        assert_eq!(error.code, AppErrorCode::HOLIDAY_CONFIG_INVALID);
        assert_eq!(fs::read_to_string(&path).unwrap(), original);
    }

    #[test]
    fn corrupt_or_invalid_v2_json_returns_error_and_is_not_overwritten() {
        let dir = tempdir().unwrap();
        let path = dir.path().join(HOLIDAY_CONFIG_FILE_NAME);

        for contents in [
            "not json",
            r#"{"version":2,"holidays":[{"date":"2026-02-30","name":"Lỗi"}]}"#,
            r#"{"version":2,"holidays":[{"date":"2026-11-03","name":"   "}]}"#,
            r#"{"version":3,"holidays":[]}"#,
        ] {
            fs::write(&path, contents).unwrap();
            let error = load_holiday_config(&path).unwrap_err();
            assert_eq!(error.code, AppErrorCode::HOLIDAY_CONFIG_INVALID);
            assert_eq!(fs::read_to_string(&path).unwrap(), contents);
        }
    }
}
