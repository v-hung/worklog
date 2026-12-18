//! Tauri commands for Excel report export and opening the exported file.

use std::path::{Path, PathBuf};
use std::process::Command;

use tauri::{AppHandle, State};

use crate::commands::config_commands::{
    load_mappings_for_app, resolve_default_template_path,
};
use crate::error::{AppError, AppErrorCode};
use crate::excel::exporter::export_report;
use crate::models::export::ExportResult;
use crate::models::report::MonthlyReportConfig;
use crate::AppState;

/// Export the Excel report for the current timelog session.
#[tauri::command]
pub fn export_excel_report(
    app: AppHandle,
    state: State<'_, AppState>,
    config: MonthlyReportConfig,
) -> Result<ExportResult, AppError> {
    let template_path = match config.template_path.as_deref().map(str::trim) {
        Some(path) if !path.is_empty() => PathBuf::from(path),
        _ => resolve_default_template_path(&app),
    };
    let mappings = load_mappings_for_app(&app)?;
    let summaries = {
        let session = state.session.lock().map_err(|_| {
            AppError::new(
                AppErrorCode::InternalError,
                "Không thể truy cập phiên làm việc hiện tại.",
            )
        })?;
        session.snapshot().summaries
    };
    export_report(&config, &summaries, &mappings, &template_path)
}

/// Open an exported report with the operating system's default application.
#[tauri::command]
pub fn open_exported_file(path: String) -> Result<(), AppError> {
    let target = validate_open_target(&path)?;
    launch_path(&target).map_err(|err| {
        AppError::new(
            AppErrorCode::InternalError,
            format!("Không thể mở tệp báo cáo: {err}"),
        )
    })
}

fn validate_open_target(path: &str) -> Result<PathBuf, AppError> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err(AppError::new(
            AppErrorCode::FileNotFound,
            "Đường dẫn tệp báo cáo không hợp lệ.",
        ));
    }
    let target = PathBuf::from(trimmed);
    if !target.is_file() {
        return Err(AppError::with_details(
            AppErrorCode::FileNotFound,
            format!("Không tìm thấy tệp báo cáo: {}", target.display()),
            serde_json::json!({ "path": trimmed }),
        ));
    }
    Ok(target)
}

fn launch_path(target: &Path) -> std::io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        // `explorer` hands the path to the shell's file association, which opens
        // the report in Excel. It returns a non-zero code even on success, so we
        // only care that the process could be started.
        Command::new("explorer").arg(target).spawn()?;
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open").arg(target).spawn()?;
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        Command::new("xdg-open").arg(target).spawn()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_export_file_is_reported_as_not_found() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("report.xlsx");
        let err = validate_open_target(&missing.to_string_lossy()).unwrap_err();
        assert_eq!(err.code, AppErrorCode::FileNotFound);
    }

    #[test]
    fn blank_export_path_is_rejected() {
        let err = validate_open_target("   ").unwrap_err();
        assert_eq!(err.code, AppErrorCode::FileNotFound);
    }
}
