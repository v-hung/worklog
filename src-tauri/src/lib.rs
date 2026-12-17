//! WorkLog Tauri backend entry point.

pub mod commands;
pub mod constants;
pub mod error;
pub mod excel;
pub mod models;
pub mod services;

use std::path::{Path, PathBuf};

use error::{AppError, AppErrorCode, WarningCode};
use models::employee::EmployeeMapping;
use models::export::ExportResult;
use models::file::{FileEntry, FileStatus, ParsedFile, RowWarning};
use models::report::{
    EmployeePeriodSummary, HolidayConfig, MonthlyReportConfig, ReportCalendar, ReportDay,
    ReportDayType, ReportWeek, TimeSheetDayData,
};
use models::timelog::{CategoryTotals, DailyUserSummary, IssueCategory, TimelogRow};
use specta_typescript::semantic::Configuration as SemanticConfiguration;
use specta_typescript::Typescript;
use tauri_specta::Builder;

/// Shared application state placeholder.
/// The timelog session store will be wired into this state in Phase 2.
#[derive(Default)]
pub struct AppState {}

/// Build the tauri-specta builder with all domain models registered for binding export.
///
/// Commands are added to this builder in later phases via `collect_commands!`.
pub fn specta_builder() -> Builder<tauri::Wry> {
    Builder::<tauri::Wry>::new()
        // Keep ISO date strings (no `Date` remap) and export finite `f64`
        // fields as plain TypeScript `number` per the IPC contract.
        .semantic_types(SemanticConfiguration::empty().enable_lossless_floats())
        // `AppError.details` is free-form JSON; JavaScript numbers are the
        // appropriate TypeScript representation for its numeric values.
        .dangerously_cast_bigints_to_number()
        .typ::<AppError>()
        .typ::<AppErrorCode>()
        .typ::<WarningCode>()
        .typ::<IssueCategory>()
        .typ::<TimelogRow>()
        .typ::<DailyUserSummary>()
        .typ::<CategoryTotals>()
        .typ::<EmployeeMapping>()
        .typ::<FileEntry>()
        .typ::<FileStatus>()
        .typ::<RowWarning>()
        .typ::<ParsedFile>()
        .typ::<MonthlyReportConfig>()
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
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running worklog application");
}
