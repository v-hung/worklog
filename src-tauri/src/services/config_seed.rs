//! Seeds the app config directory with bundled sample data on first launch.

use std::fs;
use std::path::Path;

use crate::error::{AppError, AppErrorCode};
use crate::services::embedded_resources::{EMPLOYEE_MAPPINGS_SEED, HOLIDAY_CONFIG_SEED};
use crate::services::employee_store::EMPLOYEE_MAPPINGS_FILE_NAME;
use crate::services::holiday_store::HOLIDAY_CONFIG_FILE_NAME;

/// Copy each embedded seed file into `config_dir` when the target file is
/// missing. Existing files are never overwritten, so user data survives
/// restarts and rebuilds.
pub fn seed_missing_configs(config_dir: &Path) -> Result<(), AppError> {
    let seeds: [(&str, &[u8]); 2] = [
        (EMPLOYEE_MAPPINGS_FILE_NAME, EMPLOYEE_MAPPINGS_SEED),
        (HOLIDAY_CONFIG_FILE_NAME, HOLIDAY_CONFIG_SEED),
    ];
    for (file_name, bytes) in seeds {
        let target = config_dir.join(file_name);
        if target.exists() {
            continue;
        }
        fs::create_dir_all(config_dir).map_err(|err| {
            AppError::new(
                AppErrorCode::ConfigIoError,
                format!("Không thể tạo thư mục cấu hình {}: {err}", config_dir.display()),
            )
        })?;
        fs::write(&target, bytes).map_err(|err| {
            AppError::new(
                AppErrorCode::ConfigIoError,
                format!(
                    "Không thể tạo dữ liệu mẫu {}: {err}",
                    target.display()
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

    #[test]
    fn copies_both_seed_files_into_empty_config_dir() {
        let dir = tempdir().unwrap();
        let config_dir = dir.path().join("config").join("nested");

        seed_missing_configs(&config_dir).unwrap();

        assert_eq!(
            fs::read(config_dir.join(EMPLOYEE_MAPPINGS_FILE_NAME)).unwrap(),
            EMPLOYEE_MAPPINGS_SEED
        );
        assert_eq!(
            fs::read(config_dir.join(HOLIDAY_CONFIG_FILE_NAME)).unwrap(),
            HOLIDAY_CONFIG_SEED
        );
    }

    #[test]
    fn never_overwrites_existing_user_data() {
        let dir = tempdir().unwrap();
        let config_dir = dir.path();
        fs::create_dir_all(config_dir).unwrap();
        fs::write(
            config_dir.join(EMPLOYEE_MAPPINGS_FILE_NAME),
            "[{\"shortName\":\"A\"}]",
        )
        .unwrap();

        seed_missing_configs(config_dir).unwrap();

        assert_eq!(
            fs::read_to_string(config_dir.join(EMPLOYEE_MAPPINGS_FILE_NAME)).unwrap(),
            "[{\"shortName\":\"A\"}]"
        );
        assert!(config_dir.join(HOLIDAY_CONFIG_FILE_NAME).exists());
    }
}
