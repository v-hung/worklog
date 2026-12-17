//! Persistent holiday configuration store (`holiday_config.json`).

use std::fs;
use std::path::Path;

use crate::error::{AppError, AppErrorCode};
use crate::models::report::HolidayConfig;
use crate::services::atomic_file::write_json_atomic;
use crate::services::calendar::normalize_holidays;

/// File name used to persist holidays inside the app config dir.
pub const HOLIDAY_CONFIG_FILE_NAME: &str = "holiday_config.json";

/// Load and normalize the holiday configuration.
///
/// A missing file yields an empty list. A corrupt file or an invalid ISO date
/// yields `HOLIDAY_CONFIG_INVALID` without overwriting the file.
pub fn load_holiday_config(path: &Path) -> Result<HolidayConfig, AppError> {
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            return Ok(HolidayConfig {
                holidays: Vec::new(),
            })
        }
        Err(err) => {
            return Err(AppError::new(
                AppErrorCode::ConfigIoError,
                format!("Không thể đọc tệp cấu hình ngày lễ {}: {err}", path.display()),
            ))
        }
    };

    let parsed: HolidayConfig = serde_json::from_str(&content).map_err(|err| {
        AppError::new(
            AppErrorCode::HolidayConfigInvalid,
            format!(
                "Tệp cấu hình ngày lễ {} không hợp lệ: {err}",
                path.display()
            ),
        )
    })?;

    Ok(HolidayConfig {
        holidays: normalize_holidays(&parsed.holidays),
    })
}

/// Validate (normalize sort/dedup) and atomically save the holiday config.
pub fn save_holiday_config(path: &Path, config: &HolidayConfig) -> Result<HolidayConfig, AppError> {
    let normalized = HolidayConfig {
        holidays: normalize_holidays(&config.holidays),
    };
    // Re-serializing to JSON and reading it back guards against invalid dates
    // slipping through custom callers.
    let serialized = serde_json::to_string(&normalized).map_err(|err| {
        AppError::new(
            AppErrorCode::HolidayConfigInvalid,
            format!("Không thể mã hóa cấu hình ngày lễ: {err}"),
        )
    })?;
    let round_trip: HolidayConfig = serde_json::from_str(&serialized).map_err(|err| {
        AppError::new(
            AppErrorCode::HolidayConfigInvalid,
            format!("Cấu hình ngày lễ không hợp lệ: {err}"),
        )
    })?;
    write_json_atomic(path, &round_trip, AppErrorCode::ConfigIoError)?;
    Ok(round_trip)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use tempfile::tempdir;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    #[test]
    fn missing_file_returns_empty_holidays() {
        let dir = tempdir().unwrap();
        let loaded = load_holiday_config(&dir.path().join(HOLIDAY_CONFIG_FILE_NAME)).unwrap();
        assert!(loaded.holidays.is_empty());
    }

    #[test]
    fn save_sorts_dedups_and_round_trips() {
        let dir = tempdir().unwrap();
        let path = dir.path().join(HOLIDAY_CONFIG_FILE_NAME);
        let saved = save_holiday_config(
            &path,
            &HolidayConfig {
                holidays: vec![
                    date(2026, 11, 23),
                    date(2026, 11, 3),
                    date(2026, 11, 23),
                ],
            },
        )
        .unwrap();
        assert_eq!(saved.holidays, vec![date(2026, 11, 3), date(2026, 11, 23)]);
        assert_eq!(load_holiday_config(&path).unwrap(), saved);

        let raw: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(raw["holidays"], serde_json::json!(["2026-11-03", "2026-11-23"]));
    }

    #[test]
    fn invalid_date_json_returns_holiday_config_invalid() {
        let dir = tempdir().unwrap();
        let path = dir.path().join(HOLIDAY_CONFIG_FILE_NAME);
        fs::write(&path, r#"{"holidays":["2026-02-30"]}"#).unwrap();
        let error = load_holiday_config(&path).unwrap_err();
        assert_eq!(error.code, AppErrorCode::HOLIDAY_CONFIG_INVALID);
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            r#"{"holidays":["2026-02-30"]}"#
        );
    }

    #[test]
    fn corrupt_json_returns_holiday_config_invalid_and_is_not_overwritten() {
        let dir = tempdir().unwrap();
        let path = dir.path().join(HOLIDAY_CONFIG_FILE_NAME);
        fs::write(&path, "not json").unwrap();
        let error = load_holiday_config(&path).unwrap_err();
        assert_eq!(error.code, AppErrorCode::HOLIDAY_CONFIG_INVALID);
        assert_eq!(fs::read_to_string(&path).unwrap(), "not json");
    }

    #[test]
    fn save_is_atomic_and_leaves_no_temp_files() {
        let dir = tempdir().unwrap();
        let path = dir.path().join(HOLIDAY_CONFIG_FILE_NAME);
        save_holiday_config(
            &path,
            &HolidayConfig {
                holidays: vec![date(2026, 1, 1)],
            },
        )
        .unwrap();
        let entries: Vec<String> = fs::read_dir(dir.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(entries, vec![HOLIDAY_CONFIG_FILE_NAME.to_string()]);
    }
}
