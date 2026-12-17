//! Tauri command for Excel report export.

use std::path::PathBuf;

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
