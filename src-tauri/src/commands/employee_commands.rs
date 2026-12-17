//! Tauri command handlers for employee mappings persistence.

use tauri::AppHandle;

use crate::commands::app_config_dir;
use crate::error::AppError;
use crate::models::employee::EmployeeMapping;
use crate::services::employee_store::{
    load_mappings, save_mappings, EMPLOYEE_MAPPINGS_FILE_NAME,
};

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
