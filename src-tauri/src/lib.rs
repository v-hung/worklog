//! WorkLog Tauri backend entry point.

pub mod commands;
pub mod constants;
pub mod error;
pub mod excel;
pub mod models;
pub mod services;

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use error::{AppError, AppErrorCode, WarningCode};
use models::csv_transfer::{CsvExportResult, CsvRowError};
use models::employee::EmployeeMapping;
use models::export::ExportResult;
use models::holiday::{Holiday, HolidayConfig};
use models::file::{FileEntry, FileStatus, ParsedFile, RowWarning};
use models::report::{
    AppDefaults, EmployeePeriodSummary, MonthlyReportConfig, ReportCalendar, ReportDay,
    ReportDayType, ReportWeek, TimeSheetDayData,
};
use models::timelog::{CategoryTotals, DailyUserSummary, IssueCategory, TimelogRow};
use services::session_store::{SessionStore, TimelogSessionView};
use specta_typescript::semantic::Configuration as SemanticConfiguration;
use specta_typescript::Typescript;
use tauri_specta::{collect_commands, Builder};

/// Shared application state: in-memory timelog session store.
#[derive(Default)]
pub struct AppState {
    pub session: Mutex<SessionStore>,
}

/// Build the tauri-specta builder with all domain models and commands registered.
pub fn specta_builder() -> Builder<tauri::Wry> {
    Builder::<tauri::Wry>::new()
        // Keep ISO date strings (no `Date` remap) and export finite `f64`
        // fields as plain TypeScript `number` per the IPC contract.
        .semantic_types(SemanticConfiguration::empty().enable_lossless_floats())
        // `AppError.details` is free-form JSON; JavaScript numbers are the
        // appropriate TypeScript representation for its numeric values.
        .dangerously_cast_bigints_to_number()
        .commands(collect_commands![
            commands::timelog_commands::import_timelog_files,
            commands::timelog_commands::remove_timelog_file,
            commands::timelog_commands::remove_timelog_user,
            commands::timelog_commands::clear_timelog_files,
            commands::timelog_commands::get_timelog_session,
            commands::employee_commands::list_employee_mappings,
            commands::employee_commands::save_employee_mappings,
            commands::employee_commands::import_employee_mappings_csv,
            commands::employee_commands::export_employee_mappings_csv,
            commands::config_commands::get_app_defaults,
            commands::config_commands::get_holiday_config,
            commands::config_commands::save_holiday_config,
            commands::config_commands::preview_report_calendar,
            commands::export_commands::export_excel_report,
            commands::export_commands::open_exported_file,
            commands::holiday_commands::list_holidays,
            commands::holiday_commands::save_holidays,
            commands::holiday_commands::add_holiday,
            commands::holiday_commands::update_holiday,
            commands::holiday_commands::delete_holiday,
            commands::holiday_commands::import_holidays_csv,
            commands::holiday_commands::export_holidays_csv,
        ])
        .typ::<TimelogSessionView>()
        .typ::<AppError>()
        .typ::<AppErrorCode>()
        .typ::<WarningCode>()
        .typ::<IssueCategory>()
        .typ::<TimelogRow>()
        .typ::<DailyUserSummary>()
        .typ::<CategoryTotals>()
        .typ::<EmployeeMapping>()
        .typ::<Holiday>()
        .typ::<CsvExportResult>()
        .typ::<CsvRowError>()
        .typ::<FileEntry>()
        .typ::<FileStatus>()
        .typ::<RowWarning>()
        .typ::<ParsedFile>()
        .typ::<MonthlyReportConfig>()
        .typ::<AppDefaults>()
        .typ::<HolidayConfig>()
        .typ::<ReportCalendar>()
        .typ::<ReportWeek>()
        .typ::<ReportDay>()
        .typ::<ReportDayType>()
        .typ::<TimeSheetDayData>()
        .typ::<EmployeePeriodSummary>()
        .typ::<ExportResult>()
}

/// Default output path for generated TypeScript bindings.
pub fn default_bindings_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("src")
        .join("models")
        .join("generated")
        .join("bindings.ts")
}

/// Export the TypeScript bindings for all registered models to `path`.
pub fn export_typescript_bindings(path: impl AsRef<Path>) -> Result<(), String> {
    specta_builder()
        .export(Typescript::default(), path)
        .map_err(|err| err.to_string())
}

/// Bundled seed directory, with the source tree as a dev fallback.
fn resolve_seed_dir(app: &tauri::AppHandle) -> PathBuf {
    use tauri::Manager;
    if let Ok(resource_dir) = app.path().resource_dir() {
        let candidate = resource_dir.join(services::config_seed::SEED_RESOURCE_DIR);
        if candidate.is_dir() {
            return candidate;
        }
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(services::config_seed::SEED_RESOURCE_DIR)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = specta_builder();

    #[cfg(debug_assertions)]
    builder
        .export(Typescript::default(), default_bindings_path())
        .expect("failed to export TypeScript bindings");

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::default())
        .invoke_handler(builder.invoke_handler())
        .setup(move |app| {
            builder.mount_events(app)?;
            let config_dir = commands::app_config_dir(app.handle())?;
            let seed_dir = resolve_seed_dir(app.handle());
            services::config_seed::seed_missing_configs(&config_dir, &seed_dir)
                .map_err(|err| err.message)?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running worklog application");
}
