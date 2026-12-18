//! Tauri commands for application defaults, holidays and calendar preview.

use std::path::PathBuf;

use tauri::{AppHandle, Manager};

use crate::commands::app_config_dir;
use crate::constants::calendar::DEFAULT_STANDARD_DAILY_HOURS;
use crate::constants::export::DEFAULT_TEMPLATE_RESOURCE;
use crate::error::{AppError, AppErrorCode};
use crate::models::employee::EmployeeMapping;
use crate::models::holiday::HolidayConfig;
use crate::models::report::{AppDefaults, MonthlyReportConfig, ReportCalendar};
use crate::services::calendar::build_calendar;
use crate::services::embedded_resources;
use crate::services::employee_store::{load_mappings, EMPLOYEE_MAPPINGS_FILE_NAME};
use crate::services::holiday_store::{
    load_holiday_config as load_holiday_config_file,
    save_holiday_config as save_holiday_config_file, HOLIDAY_CONFIG_FILE_NAME,
};

/// Resolve the default template path.
///
/// Priority: resource file next to the executable (installer layout / custom
/// override) → embedded copy extracted into the app config dir. The source
/// tree fallback was dropped so a standalone exe works on any machine.
pub fn resolve_default_template_path(app: &AppHandle) -> PathBuf {
    if let Ok(resource_dir) = app.path().resource_dir() {
        let candidate = resource_dir.join(DEFAULT_TEMPLATE_RESOURCE);
        if candidate.exists() {
            return candidate;
        }
        if let Some(file_name) = candidate.file_name() {
            let flat = resource_dir.join(file_name);
            if flat.exists() {
                return flat;
            }
        }
    }
    match app.path().app_config_dir() {
        Ok(config_dir) => embedded_resources::materialize_template(&config_dir),
        Err(_) => embedded_resources::materialize_template(&std::env::temp_dir().join("worklog")),
    }
}

/// Suggested output directory (Downloads, then Documents, then current dir).
pub fn resolve_default_output_dir(app: &AppHandle) -> String {
    for candidate in [
        app.path().download_dir().ok(),
        app.path().document_dir().ok(),
    ]
    .into_iter()
    .flatten()
    {
        if candidate.is_dir() {
            return candidate.to_string_lossy().into_owned();
        }
    }
    std::env::current_dir()
        .map(|path| path.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Load holidays from the app config directory.
fn load_holidays_for_app(app: &AppHandle) -> Result<HolidayConfig, AppError> {
    let path = app_config_dir(app)?.join(HOLIDAY_CONFIG_FILE_NAME);
    load_holiday_config_file(&path)
}

/// Load employee mappings from the app config directory.
pub fn load_mappings_for_app(app: &AppHandle) -> Result<Vec<EmployeeMapping>, AppError> {
    let path = app_config_dir(app)?.join(EMPLOYEE_MAPPINGS_FILE_NAME);
    load_mappings(&path)
}

/// Return default values for the export page on first open.
#[tauri::command]
pub fn get_app_defaults(app: AppHandle) -> Result<AppDefaults, AppError> {
    let holidays = load_holidays_for_app(&app).map_err(|err| {
        AppError::new(
            AppErrorCode::ConfigIoError,
            format!("Không thể đọc cấu hình ngày lễ: {}", err.message),
        )
    })?;
    let mappings = load_mappings_for_app(&app).map_err(|err| {
        AppError::new(
            AppErrorCode::ConfigIoError,
            format!("Không thể đọc cấu hình nhân sự: {}", err.message),
        )
    })?;

    Ok(AppDefaults {
        template_path: resolve_default_template_path(&app)
            .to_string_lossy()
            .into_owned(),
        default_output_dir: resolve_default_output_dir(&app),
        export_date: chrono::Local::now().date_naive(),
        standard_daily_hours: DEFAULT_STANDARD_DAILY_HOURS,
        holidays: holidays
            .holidays
            .into_iter()
            .map(|holiday| holiday.date)
            .collect(),
        default_mappings_count: mappings.len() as u32,
    })
}

/// Read the persisted holiday configuration.
#[tauri::command]
pub fn get_holiday_config(app: AppHandle) -> Result<HolidayConfig, AppError> {
    load_holidays_for_app(&app)
}

/// Validate, normalize and persist the holiday configuration.
#[tauri::command]
pub fn save_holiday_config(
    app: AppHandle,
    config: HolidayConfig,
) -> Result<HolidayConfig, AppError> {
    let path = app_config_dir(&app)?.join(HOLIDAY_CONFIG_FILE_NAME);
    save_holiday_config_file(&path, &config)
}

/// Preview the report calendar without writing any file.
#[tauri::command]
pub fn preview_report_calendar(
    config: MonthlyReportConfig,
) -> Result<ReportCalendar, AppError> {
    build_calendar(&config)
}
