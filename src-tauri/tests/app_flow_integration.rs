//! End-to-end backend flow: import CSV -> save mappings -> save holidays ->
//! preview calendar -> export Excel -> read result back -> second export `(1)`.

mod support;
use support::xlsx_assertions::open_workbook;

use std::fs;
use std::path::PathBuf;

use chrono::NaiveDate;
use worklog_lib::constants::sheets::{SHEET_TIMESHEET_TEMPLATE, REQUIRED_TEMPLATE_SHEETS};
use worklog_lib::error::{AppErrorCode, WarningCode};
use worklog_lib::excel::exporter::export_report;
use worklog_lib::models::employee::EmployeeMapping;
use worklog_lib::models::report::{HolidayConfig, MonthlyReportConfig};
use worklog_lib::services::calendar::build_calendar;
use worklog_lib::services::employee_store::{
    load_mappings, save_mappings, EMPLOYEE_MAPPINGS_FILE_NAME,
};
use worklog_lib::services::holiday_store::{
    load_holiday_config, save_holiday_config, HOLIDAY_CONFIG_FILE_NAME,
};
use worklog_lib::services::session_store::SessionStore;

fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

fn date(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).unwrap()
}

#[test]
fn full_app_flow_imports_persists_holidays_exports_and_never_overwrites() {
    let workdir = tempfile::tempdir().unwrap();
    let config_dir = workdir.path().join("config");
    let output_dir = workdir.path().join("output");
    fs::create_dir_all(&config_dir).unwrap();
    fs::create_dir_all(&output_dir).unwrap();

    // 1. Import CSV files into the in-memory session.
    let mut session = SessionStore::new();
    let view = session.import_paths(&[
        fixture_path("timelog_multi_users.csv"),
        fixture_path("timelog_quoted_multiline.csv"),
    ]);
    assert_eq!(view.files.len(), 2);
    assert!(!view.summaries.is_empty());

    // 2. Persist employee mappings and read them back.
    let mappings_path = config_dir.join(EMPLOYEE_MAPPINGS_FILE_NAME);
    let saved_mappings = save_mappings(
        &mappings_path,
        &[EmployeeMapping {
            short_name: "HungNV".to_string(),
            full_name: "Trần Văn A".to_string(),
            role: "SE".to_string(),
        }],
    )
    .unwrap();
    assert_eq!(saved_mappings.len(), 1);
    let loaded_mappings = load_mappings(&mappings_path).unwrap();
    assert_eq!(loaded_mappings, saved_mappings);

    // 3. Persist holidays and read them back (normalized).
    let holiday_path = config_dir.join(HOLIDAY_CONFIG_FILE_NAME);
    let saved_holiday_config = save_holiday_config(
        &holiday_path,
        &HolidayConfig {
            holidays: vec![date(2026, 12, 16), date(2026, 12, 16)],
        },
    )
    .unwrap();
    assert_eq!(saved_holiday_config.holidays, vec![date(2026, 12, 16)]);
    let loaded_holidays = load_holiday_config(&holiday_path).unwrap();

    // 4. Preview the report calendar.
    let template = fixture_path("template_standard.xlsx");
    let config = MonthlyReportConfig {
        year: 2026,
        month: 12,
        period_start: date(2026, 12, 14),
        period_end: date(2026, 12, 18),
        standard_days: 5,
        standard_daily_hours: 8.0,
        holidays: loaded_holidays.holidays.clone(),
        output_dir: output_dir.to_string_lossy().into_owned(),
        template_path: Some(template.to_string_lossy().into_owned()),
        export_date: date(2026, 12, 17),
    };
    let calendar = build_calendar(&config).unwrap();
    assert_eq!(calendar.period_start, date(2026, 12, 14));
    assert_eq!(calendar.period_end, date(2026, 12, 18));
    assert_eq!(calendar.working_days, 4);
    assert_eq!(calendar.holiday_days, 1);
    assert_eq!(calendar.weeks.len(), 1);
    assert!(calendar
        .weeks
        .iter()
        .flat_map(|week| week.days.iter())
        .any(|day| day.is_holiday && day.date == date(2026, 12, 16)));

    // 5. Export and verify the result.
    let first = export_report(&config, &view.summaries, &loaded_mappings, &template)
        .expect("first export succeeds");
    assert_eq!(first.file_name, "実績稼働時間管理表_製造第二課-20261217.xlsx");
    assert_eq!(first.employees_exported, 2);
    assert!(first.recalculated_cells > 0);
    assert!(first.warnings.iter().any(|warning| {
        warning.code == WarningCode::UNMAPPED_EMPLOYEE
            && warning.file_name == "Nguyễn Thị B"
    }));
    assert!(first.sheet_names.iter().any(|name| name == "TimeSheet_HungNV"));
    assert!(!first.sheet_names.contains(&SHEET_TIMESHEET_TEMPLATE.to_string()));
    for required in REQUIRED_TEMPLATE_SHEETS {
        if required != SHEET_TIMESHEET_TEMPLATE {
            assert!(first.sheet_names.iter().any(|name| name == required));
        }
    }

    let first_path = PathBuf::from(&first.output_path);
    assert!(first_path.exists());
    let first_bytes = fs::read(&first_path).unwrap();
    let workbook = open_workbook(&first_path);
    let sheet_names: Vec<&str> = workbook
        .sheet_collection()
        .iter()
        .map(|sheet| sheet.name())
        .collect();
    assert!(sheet_names.contains(&"実績稼働時間"));
    assert!(sheet_names.contains(&"集計_Dashboard"));
    assert!(sheet_names.contains(&"TimeSheet_HungNV"));
    assert!(!sheet_names.contains(&SHEET_TIMESHEET_TEMPLATE));

    // 6. Exporting a second time on the same date creates `(1)` and keeps the
    //    first file byte-for-byte unchanged.
    let second = export_report(&config, &view.summaries, &loaded_mappings, &template)
        .expect("second export succeeds");
    assert_eq!(
        second.file_name,
        "実績稼働時間管理表_製造第二課-20261217(1).xlsx"
    );
    assert_ne!(second.output_path, first.output_path);
    assert!(PathBuf::from(&second.output_path).exists());
    assert_eq!(fs::read(&first_path).unwrap(), first_bytes);

    // 7. No employees in the period yields the typed error and creates no file.
    let mut empty_config = config.clone();
    empty_config.period_start = date(2026, 1, 1);
    empty_config.period_end = date(2026, 1, 31);
    let error = export_report(&empty_config, &view.summaries, &loaded_mappings, &template)
        .unwrap_err();
    assert_eq!(error.code, AppErrorCode::NO_EMPLOYEES_IN_PERIOD);
}
