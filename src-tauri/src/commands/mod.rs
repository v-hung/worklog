//! Tauri command handlers exposed to the React frontend.

pub mod config_commands;
pub mod employee_commands;
pub mod export_commands;
pub mod holiday_commands;
pub mod timelog_commands;

use std::path::PathBuf;

use tauri::{AppHandle, Manager};

use crate::error::{AppError, AppErrorCode};

/// Resolve the application config directory used for persisted JSON configs.
pub fn app_config_dir(app: &AppHandle) -> Result<PathBuf, AppError> {
    app.path().app_config_dir().map_err(|err| {
        AppError::new(
            AppErrorCode::ConfigIoError,
            format!("Không thể xác định thư mục cấu hình ứng dụng: {err}"),
        )
    })
}
