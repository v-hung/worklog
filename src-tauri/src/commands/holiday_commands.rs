//! Tauri commands for holiday Settings CRUD and CSV transfer.

use std::path::Path;

use chrono::NaiveDate;
use tauri::AppHandle;

use crate::commands::app_config_dir;
use crate::error::AppError;
use crate::models::csv_transfer::CsvExportResult;
use crate::models::holiday::{Holiday, HolidayConfig};
use crate::services::holiday_store::{
    add_holiday as add_holiday_in_store, delete_holiday as delete_holiday_in_store,
    load_holiday_config, save_holiday_config, update_holiday as update_holiday_in_store,
    HOLIDAY_CONFIG_FILE_NAME,
};
use crate::services::settings_csv::{
    export_holidays_csv as export_holidays_csv_file,
    import_holidays_csv as import_holidays_csv_file,
};

fn holiday_config_path(app: &AppHandle) -> Result<std::path::PathBuf, AppError> {
    Ok(app_config_dir(app)?.join(HOLIDAY_CONFIG_FILE_NAME))
}

/// Read the normalized v2 holiday configuration.
#[tauri::command]
pub fn list_holidays(app: AppHandle) -> Result<HolidayConfig, AppError> {
    let path = holiday_config_path(&app)?;
    load_holiday_config(&path)
}

/// Validate and persist the whole holiday configuration atomically.
#[tauri::command]
pub fn save_holidays(app: AppHandle, config: HolidayConfig) -> Result<HolidayConfig, AppError> {
    let path = holiday_config_path(&app)?;
    save_holiday_config(&path, &config)
}

/// Add one holiday entry and persist atomically.
#[tauri::command]
pub fn add_holiday(app: AppHandle, holiday: Holiday) -> Result<HolidayConfig, AppError> {
    let path = holiday_config_path(&app)?;
    add_holiday_in_store(&path, holiday)
}

/// Update the entry identified by `original_date` and persist atomically.
#[tauri::command]
pub fn update_holiday(
    app: AppHandle,
    original_date: NaiveDate,
    holiday: Holiday,
) -> Result<HolidayConfig, AppError> {
    let path = holiday_config_path(&app)?;
    update_holiday_in_store(&path, original_date, holiday)
}

/// Delete the entry for `date` and persist atomically.
#[tauri::command]
pub fn delete_holiday(app: AppHandle, date: NaiveDate) -> Result<HolidayConfig, AppError> {
    let path = holiday_config_path(&app)?;
    delete_holiday_in_store(&path, date)
}

/// Import holidays from CSV and atomically replace the persisted store.
#[tauri::command]
pub fn import_holidays_csv(app: AppHandle, path: String) -> Result<HolidayConfig, AppError> {
    let store_path = holiday_config_path(&app)?;
    import_holidays_csv_file(Path::new(&path), &store_path)
}

/// Export the given holidays to CSV without overwriting an existing file.
#[tauri::command]
pub fn export_holidays_csv(
    path: String,
    holidays: Vec<Holiday>,
) -> Result<CsvExportResult, AppError> {
    export_holidays_csv_file(Path::new(&path), &holidays)
}
