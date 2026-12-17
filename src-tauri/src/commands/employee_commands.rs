//! Tauri command handlers for employee mappings persistence.

use std::path::Path;

use tauri::AppHandle;

use crate::commands::app_config_dir;
use crate::error::AppError;
use crate::models::csv_transfer::CsvExportResult;
use crate::models::employee::EmployeeMapping;
use crate::services::employee_store::{
    load_mappings, save_mappings, EMPLOYEE_MAPPINGS_FILE_NAME,
};
use crate::services::settings_csv::{export_mappings_csv, import_mappings_csv};

/// Load the persisted employee mappings from the app config directory.
#[tauri::command]
pub fn list_employee_mappings(app: AppHandle) -> Result<Vec<EmployeeMapping>, AppError> {
    let path = app_config_dir(&app)?.join(EMPLOYEE_MAPPINGS_FILE_NAME);
    load_mappings(&path)
}

/// Validate and persist the employee mappings, returning the normalized list.
#[tauri::command]
pub fn save_employee_mappings(
    app: AppHandle,
    mappings: Vec<EmployeeMapping>,
) -> Result<Vec<EmployeeMapping>, AppError> {
    let path = app_config_dir(&app)?.join(EMPLOYEE_MAPPINGS_FILE_NAME);
    save_mappings(&path, &mappings)
}

/// Import mappings from CSV, atomically replace the store and return the list.
#[tauri::command]
pub fn import_employee_mappings_csv(
    app: AppHandle,
    path: String,
) -> Result<Vec<EmployeeMapping>, AppError> {
    let store_path = app_config_dir(&app)?.join(EMPLOYEE_MAPPINGS_FILE_NAME);
    import_mappings_csv(Path::new(&path), &store_path)
}

/// Validate and export the given mappings to CSV without overwriting.
#[tauri::command]
pub fn export_employee_mappings_csv(
    path: String,
    mappings: Vec<EmployeeMapping>,
) -> Result<CsvExportResult, AppError> {
    export_mappings_csv(Path::new(&path), &mappings)
}
