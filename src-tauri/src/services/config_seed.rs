//! Seeds the app config directory with bundled sample data on first launch.

use std::fs;
use std::path::Path;

use crate::error::{AppError, AppErrorCode};
use crate::services::employee_store::EMPLOYEE_MAPPINGS_FILE_NAME;
use crate::services::holiday_store::HOLIDAY_CONFIG_FILE_NAME;

/// Bundled seed directory, relative to the resource root.
pub const SEED_RESOURCE_DIR: &str = "resources/seed";

/// Copy each seed file into `config_dir` when the target file is missing.
/// Existing files are never overwritten, so user data survives restarts and rebuilds.
pub fn seed_missing_configs(config_dir: &Path, seed_dir: &Path) -> Result<(), AppError> {
    for file_name in [EMPLOYEE_MAPPINGS_FILE_NAME, HOLIDAY_CONFIG_FILE_NAME] {
        let target = config_dir.join(file_name);
        if target.exists() {
            continue;
        }
        let source = seed_dir.join(file_name);
        fs::create_dir_all(config_dir).map_err(|err| {
            AppError::new(
                AppErrorCode::ConfigIoError,
                format!("Không thể tạo thư mục cấu hình {}: {err}", config_dir.display()),
            )
        })?;
        fs::copy(&source, &target).map_err(|err| {
            AppError::new(
                AppErrorCode::ConfigIoError,
                format!(
                    "Không thể tạo dữ liệu mẫu {} từ {}: {err}",
                    target.display(),
                    source.display()
                ),
            )
        })?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn write_seed(seed_dir: &Path) {
        fs::create_dir_all(seed_dir).unwrap();
        fs::write(seed_dir.join(EMPLOYEE_MAPPINGS_FILE_NAME), "[]\n").unwrap();
        fs::write(seed_dir.join(HOLIDAY_CONFIG_FILE_NAME), "{\"version\":2,\"holidays\":[]}").unwrap();
    }

    #[test]
    fn copies_both_seed_files_into_empty_config_dir() {
        let dir = tempdir().unwrap();
        let seed_dir = dir.path().join("seed");
        let config_dir = dir.path().join("config").join("nested");
        write_seed(&seed_dir);

        seed_missing_configs(&config_dir, &seed_dir).unwrap();

        assert_eq!(
            fs::read_to_string(config_dir.join(EMPLOYEE_MAPPINGS_FILE_NAME)).unwrap(),
            "[]\n"
        );
        assert_eq!(
            fs::read_to_string(config_dir.join(HOLIDAY_CONFIG_FILE_NAME)).unwrap(),
            "{\"version\":2,\"holidays\":[]}"
        );
    }

    #[test]
    fn never_overwrites_existing_user_data() {
        let dir = tempdir().unwrap();
        let seed_dir = dir.path().join("seed");
        let config_dir = dir.path().join("config");
        write_seed(&seed_dir);
        fs::create_dir_all(&config_dir).unwrap();
        fs::write(config_dir.join(EMPLOYEE_MAPPINGS_FILE_NAME), "[{\"shortName\":\"A\"}]").unwrap();

        seed_missing_configs(&config_dir, &seed_dir).unwrap();

        assert_eq!(
            fs::read_to_string(config_dir.join(EMPLOYEE_MAPPINGS_FILE_NAME)).unwrap(),
            "[{\"shortName\":\"A\"}]"
        );
        assert!(config_dir.join(HOLIDAY_CONFIG_FILE_NAME).exists());
    }

    #[test]
    fn bundled_seed_files_parse_with_stores() {
        use crate::services::employee_store::load_mappings;
        use crate::services::holiday_store::load_holiday_config;

        let seed_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(SEED_RESOURCE_DIR);
        load_mappings(&seed_dir.join(EMPLOYEE_MAPPINGS_FILE_NAME)).unwrap();
        let holidays = load_holiday_config(&seed_dir.join(HOLIDAY_CONFIG_FILE_NAME)).unwrap();
        assert_eq!(holidays.holidays.len(), 23);
    }
}
