//! Integration tests for normalizing legacy fixed SUM ranges from templates.

mod support;
use support::xlsx_assertions::*;

use std::path::PathBuf;

use chrono::NaiveDate;
use worklog_lib::constants::export::output_file_name;
use worklog_lib::constants::sheets::{SHEET_SUMMARY, SHEET_TIMESHEET_PREFIX};
use worklog_lib::excel::exporter::export_report;
use worklog_lib::excel::recalculator::{recalculate_workbook, EvaluatedValue};
use worklog_lib::excel::workbook_utils::{insert_rows_safe, remove_rows_safe};
use worklog_lib::models::employee::EmployeeMapping;
use worklog_lib::models::report::MonthlyReportConfig;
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

fn fixture_summaries() -> Vec<worklog_lib::models::timelog::DailyUserSummary> {
    let mut store = SessionStore::new();
    store
        .import_paths(&[
            fixture_path("timelog_multi_users.csv"),
            fixture_path("timelog_quoted_multiline.csv"),
            fixture_path("timelog_invalid_rows.csv"),
        ])
        .summaries
}

fn mappings() -> Vec<EmployeeMapping> {
    vec![EmployeeMapping {
        short_name: "HungNV".to_string(),
        full_name: "Trần Văn A".to_string(),
        role: "SE".to_string(),
    }]
}

#[test]
fn legacy_template_fixed_ranges_are_normalized_and_recalculated_without_touching_fixtures() {
    let output_dir = tempfile::tempdir().unwrap();
    let legacy_template = fixture_path("template_legacy_formulas.xlsx");
    let standard_template = fixture_path("template_standard.xlsx");
    let legacy_before = file_fingerprint(&legacy_template);
    let standard_before = file_fingerprint(&standard_template);

    let config = MonthlyReportConfig {
        year: 2026,
        month: 12,
        period_start: date(2026, 12, 14),
        period_end: date(2026, 12, 18),
        standard_daily_hours: 8.0,
        holidays: vec![date(2026, 12, 16)],
        output_dir: output_dir.path().to_string_lossy().into_owned(),
        template_path: Some(legacy_template.to_string_lossy().into_owned()),
    };
    let summaries = fixture_summaries();

    let result = export_report(&config, &summaries, &mappings(), &legacy_template)
        .expect("export with legacy formula template succeeds");

    assert_eq!(
        result.file_name,
        output_file_name(config.period_start, config.period_end)
    );
    assert_eq!(result.employees_exported, 2);

    let output_path = PathBuf::from(&result.output_path);
    let workbook = open_workbook(&output_path);

    // Summary total row for 2 employees: t = 9 + 2 = 11 -> SUM(D9:D10).
    assert_eq!(formula(&workbook, SHEET_SUMMARY, "D11"), "SUM(D9:D10)");
    assert_eq!(
        formula(&workbook, SHEET_SUMMARY, "J11"),
        "SUM(J9:J10)"
    );

    // TimeSheet total row for 5 days: t = 6 + 5 = 11 -> SUM(D6:D10).
    let hung_sheet = format!("{SHEET_TIMESHEET_PREFIX}HungNV");
    assert_eq!(formula(&workbook, &hung_sheet, "D11"), "SUM(D6:D10)");
    assert_eq!(formula(&workbook, &hung_sheet, "I11"), "SUM(I6:I10)");

    // No generated cell formula may keep the legacy fixed ranges.
    for sheet in workbook.sheet_collection() {
        for cell in sheet.cells() {
            if cell.is_formula() {
                let text = cell.formula();
                assert!(
                    !text.contains("D6:D28") && !text.contains("D9:D28"),
                    "legacy fixed range remained in {}: {text}",
                    sheet.name()
                );
            }
        }
    }

    let summary_xml = sheet_xml(&output_path, SHEET_SUMMARY);
    assert!(summary_xml.contains("<v>54.25</v>"));
    assert!(!summary_xml.contains("D9:D28"));
    assert!(!summary_xml.contains("#REF!"));
    assert!(!summary_xml.contains("#VALUE!"));

    let hung_xml = sheet_xml(&output_path, &hung_sheet);
    assert!(!hung_xml.contains("D6:D28"));
    assert!(!hung_xml.contains("#REF!"));
    assert!(!hung_xml.contains("#VALUE!"));

    let workbook_xml = zip_part(&output_path, "xl/workbook.xml").unwrap();
    assert!(workbook_xml.contains("fullCalcOnLoad=\"1\""));

    // Both the legacy fixture used for export and the standard fixture remain
    // byte-for-byte untouched.
    assert_eq!(file_fingerprint(&legacy_template), legacy_before);
    assert_eq!(file_fingerprint(&standard_template), standard_before);
}

#[test]
fn normalized_dynamic_ranges_recalculate_after_inserting_and_removing_rows() {
    let output_dir = tempfile::tempdir().unwrap();
    let legacy_template = fixture_path("template_legacy_formulas.xlsx");
    let config = MonthlyReportConfig {
        year: 2026,
        month: 12,
        period_start: date(2026, 12, 14),
        period_end: date(2026, 12, 18),
        standard_daily_hours: 8.0,
        holidays: vec![date(2026, 12, 16)],
        output_dir: output_dir.path().to_string_lossy().into_owned(),
        template_path: Some(legacy_template.to_string_lossy().into_owned()),
    };
    let summaries = fixture_summaries();
    let result = export_report(&config, &summaries, &mappings(), &legacy_template)
        .expect("legacy template export succeeds");
    let mut workbook = open_workbook(&PathBuf::from(&result.output_path));
    assert_eq!(formula(&workbook, SHEET_SUMMARY, "D11"), "SUM(D9:D10)");

    // Insert a data row above the summary total: formula expands and recalculates.
    {
        let summary = workbook.sheet_by_name_mut(SHEET_SUMMARY).unwrap();
        insert_rows_safe(summary, 10, 1);
        summary.cell_mut("D10").set_value_number(4.0);
    }
    assert_eq!(formula(&workbook, SHEET_SUMMARY, "D12"), "SUM(D9:D11)");
    let inserted = recalculate_workbook(&workbook).unwrap();
    let total_after_insert = inserted
        .values
        .get(&(SHEET_SUMMARY.to_string(), 4, 12))
        .and_then(EvaluatedValue::as_number)
        .expect("D12 must be numeric after insert");
    assert!((total_after_insert - 58.25).abs() <= 1e-9);

    // Remove the inserted row: formula shrinks back and recalculates.
    {
        let summary = workbook.sheet_by_name_mut(SHEET_SUMMARY).unwrap();
        remove_rows_safe(summary, 10, 1);
    }
    assert_eq!(formula(&workbook, SHEET_SUMMARY, "D11"), "SUM(D9:D10)");
    let removed = recalculate_workbook(&workbook).unwrap();
    let total_after_remove = removed
        .values
        .get(&(SHEET_SUMMARY.to_string(), 4, 11))
        .and_then(EvaluatedValue::as_number)
        .expect("D11 must be numeric after remove");
    assert!((total_after_remove - 54.25).abs() <= 1e-9);

    // The normalized timesheet total also recalcs cleanly with its dynamic range.
    let hung_sheet = format!("{SHEET_TIMESHEET_PREFIX}HungNV");
    assert_eq!(formula(&workbook, &hung_sheet, "D11"), "SUM(D6:D10)");
}
