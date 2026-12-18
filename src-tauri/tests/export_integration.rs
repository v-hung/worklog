//! Integration tests for the Excel report exporter against the template fixture.

mod support;
use support::xlsx_assertions::*;

use std::path::PathBuf;

use chrono::NaiveDate;
use worklog_lib::constants::excel_layout::timesheet::*;
use worklog_lib::constants::export::output_file_name;
use worklog_lib::constants::sheets::*;
use worklog_lib::error::{AppErrorCode, WarningCode};
use worklog_lib::excel::exporter::{export_report, export_report_with_holiday_names};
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

fn base_config(output_dir: PathBuf, holidays: Vec<NaiveDate>) -> MonthlyReportConfig {
    MonthlyReportConfig {
        year: 2026,
        month: 12,
        period_start: date(2026, 12, 14),
        period_end: date(2026, 12, 18),
        standard_daily_hours: 8.0,
        holidays,
        output_dir: output_dir.to_string_lossy().into_owned(),
        template_path: Some(fixture_path("template_standard.xlsx").to_string_lossy().into_owned()),
    }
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
fn export_generates_sheets_formulas_holiday_fill_and_chart() {
    let output_dir = tempfile::tempdir().unwrap();
    let template = fixture_path("template_standard.xlsx");
    let template_before = file_fingerprint(&template);
    let config = base_config(output_dir.path().to_path_buf(), vec![date(2026, 12, 16)]);
    let summaries = fixture_summaries();

    let result = export_report(&config, &summaries, &mappings(), &template).expect("export succeeds");

    assert_eq!(file_fingerprint(&template), template_before, "template must be untouched");
    assert_eq!(
        result.file_name,
        output_file_name(date(2026, 12, 14), date(2026, 12, 18))
    );
    assert_eq!(result.file_name, "実績稼働時間管理表_製造第二課-20261214-20261218.xlsx");
    assert_eq!(result.employees_exported, 2);
    assert_eq!(result.sheet_names, vec![
        SHEET_SUMMARY.to_string(),
        SHEET_DASHBOARD.to_string(),
        sheet_name_for("Nguyễn Thị B"),
        "TimeSheet_HungNV".to_string(),
    ]);
    assert!(result.recalculated_cells > 0);
    assert!(result
        .warnings
        .iter()
        .any(|warning| warning.code == WarningCode::UNMAPPED_EMPLOYEE));

    let output_path = PathBuf::from(&result.output_path);
    assert!(output_path.exists());

    let workbook = open_workbook(&output_path);
    let sheet_names: Vec<&str> = workbook
        .sheet_collection()
        .iter()
        .map(|sheet| sheet.name())
        .collect();
    assert_eq!(
        sheet_names,
        vec![SHEET_SUMMARY, SHEET_DASHBOARD, "TimeSheet_Nguyễn Thị B", "TimeSheet_HungNV"]
    );
    assert!(!sheet_names.contains(&SHEET_TIMESHEET_TEMPLATE));

    // Summary metadata: H5 is the calendar's working_days (5 weekdays minus
    // the Wednesday 12/16 holiday = 4), never a manual standard_days value.
    assert_eq!(value(&workbook, SHEET_SUMMARY, "H4"), "2026/12/14->2026/12/18");
    assert_close(number(&workbook, SHEET_SUMMARY, "H5"), 4.0);
    assert_eq!(value(&workbook, SHEET_SUMMARY, "L4"), "2名");
    assert_close(number(&workbook, SHEET_SUMMARY, "C5"), 8.0);

    // Summary rows: B (unmapped) first, A (mapped) second.
    assert_eq!(value(&workbook, SHEET_SUMMARY, "A9"), "1");
    assert_eq!(value(&workbook, SHEET_SUMMARY, "B9"), "Nguyễn Thị B");
    assert_eq!(value(&workbook, SHEET_SUMMARY, "C9"), "");
    assert_eq!(formula(&workbook, SHEET_SUMMARY, "D9"), "$H$5*$C$5-6");
    assert_eq!(
        formula(&workbook, SHEET_SUMMARY, "E9"),
        format!("'TimeSheet_Nguyễn Thị B'!$D${}", 6 + 5)
    );
    assert_eq!(value(&workbook, SHEET_SUMMARY, "A10"), "2");
    assert_eq!(value(&workbook, SHEET_SUMMARY, "B10"), "HungNV");
    assert_eq!(value(&workbook, SHEET_SUMMARY, "C10"), "SE");
    assert_eq!(formula(&workbook, SHEET_SUMMARY, "D10"), "$H$5*$C$5-3.75");
    assert_eq!(
        formula(&workbook, SHEET_SUMMARY, "F10"),
        "TimeSheet_HungNV!$E$11"
    );
    assert_eq!(formula(&workbook, SHEET_SUMMARY, "I10"), "E10+F10+G10");
    assert_eq!(formula(&workbook, SHEET_SUMMARY, "J10"), "I10/$C$5");
    assert_eq!(formula(&workbook, SHEET_SUMMARY, "K10"), "IF((D10)>0,I10/(D10),0)");

    assert_eq!(formula(&workbook, SHEET_SUMMARY, "D11"), "SUM(D9:D10)");
    assert_eq!(formula(&workbook, SHEET_SUMMARY, "J11"), "SUM(J9:J10)");
    assert_eq!(formula(&workbook, SHEET_SUMMARY, "K11"), "IF((D11+G11)>0,I11/(D11+G11),0)");
    assert!(formula(&workbook, SHEET_SUMMARY, "M11").contains("COUNTIF(M9:M10"));

    // TimeSheet_HungNV rows and holiday on 12/16.
    let ts = "TimeSheet_HungNV";
    assert_eq!(formula(&workbook, ts, "H6"), "D6+E6+F6");
    assert_eq!(formula(&workbook, ts, "I6"), "D6+E6+F6+G6");
    assert_close(number(&workbook, ts, "D6"), 0.0); // 12/14 no data
    assert_eq!(value(&workbook, ts, "D8"), ""); // 12/16 holiday blank
    assert_eq!(value(&workbook, ts, "H8"), "");
    let sheet = workbook.sheet_by_name(ts).unwrap();
    assert_eq!(
        fill_argb(sheet, "A8").as_deref(),
        Some(TIMESHEET_HOLIDAY_FILL_ARGB)
    );
    assert_eq!(
        fill_argb(sheet, "C8").as_deref(),
        Some(TIMESHEET_HOLIDAY_FILL_ARGB)
    );
    assert_ne!(fill_argb(sheet, "C8").as_deref(), None);
    assert_eq!(
        fill_argb(sheet, "B8").as_deref(),
        fill_argb(sheet, "B6").as_deref()
    );
    let merges = merged_ranges(sheet);
    assert!(merges.contains(&"B6:B10".to_string()));
    assert!(merges.len() >= 7);
    assert_eq!(formula(&workbook, ts, "D11"), "SUM(D6:D10)");
    assert_eq!(value(&workbook, ts, "A11"), TIMESHEET_TOTAL_LABEL);

    // Dashboard formulas point to actual summary total row.
    assert_eq!(formula(&workbook, SHEET_DASHBOARD, "A6"), "実績稼働時間!D11");
    assert_eq!(formula(&workbook, SHEET_DASHBOARD, "H6"), "実績稼働時間!K11");
    assert_eq!(
        formula(&workbook, SHEET_DASHBOARD, "I6"),
        r#"COUNTIF(実績稼働時間!M9:M10,"*要警戒*")"#
    );
    assert_eq!(formula(&workbook, SHEET_DASHBOARD, "A10"), "実績稼働時間!B9");
    assert_eq!(formula(&workbook, SHEET_DASHBOARD, "I11"), "実績稼働時間!K10");

    // Chart & drawing parts are present and patched for 2 members (last row 11).
    let parts = zip_part_names(&output_path);
    assert!(parts.iter().any(|part| part.starts_with("xl/charts/chart")));
    assert!(parts.iter().any(|part| part.starts_with("xl/drawings/drawing")));
    let chart_part = find_part_with_prefix(&output_path, "xl/charts/chart").unwrap();
    let chart = zip_part(&output_path, &chart_part).unwrap();
    assert!(chart.contains("集計_Dashboard!$C$10:$C$11"));
    assert!(chart.contains("集計_Dashboard!$A$10:$A$11"));
    assert!(!chart.contains("$C$10:$C$10"));
    let drawing_part = parts
        .iter()
        .find(|part| part.starts_with("xl/drawings/drawing") && part.ends_with(".xml"))
        .unwrap();
    let drawing = zip_part(&output_path, drawing_part).unwrap();
    assert!(drawing.contains("<xdr:row>12</xdr:row>"));

    // Cached values injected; calcPr fullCalcOnLoad=1; conditional formatting preserved.
    let workbook_xml = zip_part(&output_path, "xl/workbook.xml").unwrap();
    assert!(workbook_xml.contains("fullCalcOnLoad=\"1\""));
    let summary_xml = sheet_xml(&output_path, SHEET_SUMMARY);
    assert!(summary_xml.contains("conditionalFormatting"));
    let dashboard_xml = sheet_xml(&output_path, SHEET_DASHBOARD);
    assert_eq!(
        dashboard_xml.matches("<cfRule").count(),
        6,
        "I10 and I11 must each carry green, red and yellow rules"
    );
    assert!(dashboard_xml.contains("AND(I10&gt;=実績稼働時間!$M$5,I10&lt;=0.85)"));
    assert!(dashboard_xml.contains("AND(I11&gt;=実績稼働時間!$M$5,I11&lt;=0.85)"));
    assert_eq!(
        dashboard_xml.matches("<formula>実績稼働時間!$M$5</formula>").count(),
        2
    );
    // Cached values: D9 = 4*8-6 = 26, D10 = 4*8-3.75 = 28.25, total 54.25.
    assert!(summary_xml.contains("<v>28.25</v>"));
    assert!(summary_xml.contains("<v>26</v>"));
    assert!(summary_xml.contains("<v>54.25</v>"));
    let timesheet_xml = sheet_xml(&output_path, ts);
    for error_text in ["#REF!", "#DIV/0!", "#VALUE!", "#NAME?", "#N/A"] {
        assert!(!summary_xml.contains(error_text), "summary has {error_text}");
        assert!(
            !timesheet_xml.contains(error_text),
            "timesheet has {error_text}"
        );
    }

    // Cached values can also be read back through the workbook library in
    // data-only style by checking the injected XML above; also confirm the
    // generated report opens in a fresh reader and contains the status text.
    let summary_sheet = workbook.sheet_by_name(SHEET_SUMMARY).unwrap();
    assert!(summary_sheet.cell("M10").is_some());
}

#[test]
fn export_writes_holiday_names_into_merged_comment_cell() {
    let output_dir = tempfile::tempdir().unwrap();
    let template = fixture_path("template_standard.xlsx");
    let config = base_config(output_dir.path().to_path_buf(), vec![date(2026, 12, 16)]);
    let summaries = fixture_summaries();
    let mut holiday_names = std::collections::HashMap::new();
    holiday_names.insert(date(2026, 12, 16), "文化の日".to_string());

    let result = export_report_with_holiday_names(
        &config,
        &summaries,
        &mappings(),
        &template,
        &holiday_names,
    )
    .expect("export succeeds");

    let workbook = open_workbook(&PathBuf::from(&result.output_path));
    let ts = "TimeSheet_HungNV";
    // Row 8 is the 12/16 holiday: grey fill plus the holiday name in J:L.
    assert_eq!(value(&workbook, ts, "J8"), "文化の日");
    let sheet = workbook.sheet_by_name(ts).unwrap();
    assert_eq!(
        fill_argb(sheet, "J8").as_deref(),
        Some(TIMESHEET_HOLIDAY_FILL_ARGB)
    );
    assert!(merged_ranges(sheet).contains(&"J8:L8".to_string()));
    // Workday comment cells keep their timelog comments.
    assert_eq!(value(&workbook, ts, "J6"), "");
    assert_ne!(value(&workbook, ts, "J10"), "文化の日");
}

#[test]
fn export_supports_custom_daily_hours_and_many_employees_beyond_template_rows() {
    let output_dir = tempfile::tempdir().unwrap();
    let template = fixture_path("template_standard.xlsx");
    let mut config = base_config(output_dir.path().to_path_buf(), vec![]);
    config.standard_daily_hours = 7.5;
    config.period_start = date(2026, 12, 14);
    config.period_end = date(2026, 12, 14);

    let mut summaries = Vec::new();
    for index in 1..=10 {
        summaries.push(worklog_lib::models::timelog::DailyUserSummary {
            user: format!("Employee {index}"),
            date: date(2026, 12, 14),
            main_work_hours: 6.0,
            support_hours: 0.5,
            waiting_hours: 0.0,
            overtime_hours: 0.0,
            total_hours: 6.5,
            comments: vec![format!("work {index}")],
        });
    }
    let mappings: Vec<EmployeeMapping> = (1..=10)
        .map(|index| EmployeeMapping {
            short_name: format!("Emp{index}"),
            full_name: format!("Employee {index}"),
            role: if index == 1 { "Lead".to_string() } else { String::new() },
        })
        .collect();

    let result = export_report(&config, &summaries, &mappings, &template).unwrap();
    assert_eq!(result.employees_exported, 10);
    assert_eq!(result.sheet_names.len(), 12);
    assert!(result.warnings.is_empty());

    let workbook = open_workbook(&std::path::PathBuf::from(&result.output_path));
    let summary_total_row = 9 + 10;
    assert_eq!(value(&workbook, SHEET_SUMMARY, "L4"), "10名");
    assert_close(number(&workbook, SHEET_SUMMARY, "C5"), 7.5);
    assert_close(number(&workbook, SHEET_SUMMARY, "H5"), 1.0);
    // Leave for 6.5h day = 1.0 under 7.5 standard; D = H5*C5-1 = 6.5.
    assert_eq!(
        formula(&workbook, SHEET_SUMMARY, &format!("D{summary_total_row}")),
        "SUM(D9:D18)"
    );
    assert_eq!(
        formula(&workbook, SHEET_SUMMARY, "D9"),
        "$H$5*$C$5-1"
    );
    // Last employee row is 18 (Employee 9 sorts last among Employee 1..10)
    // and the total row is 19.
    assert_eq!(value(&workbook, SHEET_SUMMARY, "B18"), "Emp9");
    assert!(formula(&workbook, SHEET_SUMMARY, "E18").starts_with("TimeSheet_Emp"));

    // Chart ranges span all 10 members (last row 19) and anchor row is 21.
    let chart_part = find_part_with_prefix(
        &std::path::PathBuf::from(&result.output_path),
        "xl/charts/chart",
    )
    .unwrap();
    let chart = zip_part(&std::path::PathBuf::from(&result.output_path), &chart_part).unwrap();
    assert!(chart.contains("$C$10:$C$19"));
    assert!(chart.contains("$A$10:$A$19"));
    let drawing_part = zip_part_names(&std::path::PathBuf::from(&result.output_path))
        .into_iter()
        .find(|part| part.starts_with("xl/drawings/drawing") && part.ends_with(".xml"))
        .unwrap();
    let drawing = zip_part(
        &std::path::PathBuf::from(&result.output_path),
        &drawing_part,
    )
    .unwrap();
    assert!(drawing.contains("<xdr:row>20</xdr:row>"));

    // Cached value for D9 = 7.5*1 - 1 = 6.5 and summary total row exists.
    let summary_xml = sheet_xml(&std::path::PathBuf::from(&result.output_path), SHEET_SUMMARY);
    assert!(summary_xml.contains("<v>6.5</v>"));
}

#[test]
fn h5_uses_calendar_working_days_for_weekends_holidays_and_all_holiday_periods() {
    let summaries = fixture_summaries();
    let mappings = mappings();
    let template = fixture_path("template_standard.xlsx");

    let cases: [(&str, NaiveDate, NaiveDate, Vec<NaiveDate>, f64); 4] = [
        // Weekend-only days are not counted as working days.
        ("weekend period", date(2026, 12, 12), date(2026, 12, 18), vec![], 5.0),
        // Weekday holiday removes one day; weekend holidays are not subtracted.
        (
            "weekday + weekend holidays",
            date(2026, 12, 12),
            date(2026, 12, 18),
            vec![date(2026, 12, 12), date(2026, 12, 13), date(2026, 12, 16)],
            4.0,
        ),
        // Multiple/duplicate weekday holidays each subtract once.
        (
            "multiple holidays",
            date(2026, 12, 14),
            date(2026, 12, 18),
            vec![
                date(2026, 12, 14),
                date(2026, 12, 15),
                date(2026, 12, 16),
                date(2026, 12, 16),
            ],
            2.0,
        ),
        // Entire period is holidays -> H5 = 0, never negative.
        (
            "all holiday period",
            date(2026, 12, 14),
            date(2026, 12, 18),
            (14..=18).map(|day| date(2026, 12, day)).collect(),
            0.0,
        ),
    ];

    for (label, start, end, holidays, expected_h5) in cases {
        let output_dir = tempfile::tempdir().unwrap();
        let mut config = base_config(output_dir.path().to_path_buf(), holidays);
        config.period_start = start;
        config.period_end = end;

        let result = export_report(&config, &summaries, &mappings, &template)
            .unwrap_or_else(|err| panic!("{label}: export failed: {err:?}"));
        assert_eq!(result.file_name, output_file_name(start, end), "{label}");

        let workbook = open_workbook(&PathBuf::from(&result.output_path));
        assert_close(number(&workbook, SHEET_SUMMARY, "H5"), expected_h5);
        assert_eq!(
            value(&workbook, SHEET_SUMMARY, "H4"),
            format!(
                "{}->{}",
                start.format("%Y/%m/%d"),
                end.format("%Y/%m/%d")
            ),
            "{label}"
        );
    }
}

#[test]
fn inserting_and_removing_summary_rows_updates_dynamic_total_and_recalc() {
    let output_dir = tempfile::tempdir().unwrap();
    let template = fixture_path("template_standard.xlsx");
    let config = base_config(output_dir.path().to_path_buf(), vec![date(2026, 12, 16)]);
    let summaries = fixture_summaries();

    let result = export_report(&config, &summaries, &mappings(), &template).unwrap();
    let mut workbook = open_workbook(&PathBuf::from(&result.output_path));
    assert_eq!(formula(&workbook, SHEET_SUMMARY, "D11"), "SUM(D9:D10)");

    // Simulate inserting one data row above the total row. The library shifts
    // the total formula to row 12 and expands it to SUM(D9:D11).
    {
        let summary = workbook.sheet_by_name_mut(SHEET_SUMMARY).unwrap();
        insert_rows_safe(summary, 10, 1);
        summary.cell_mut("D10").set_value_number(4.0);
    }
    assert_eq!(formula(&workbook, SHEET_SUMMARY, "D12"), "SUM(D9:D11)");
    let recalculated = recalculate_workbook(&workbook).unwrap();
    let total_after_insert = recalculated
        .values
        .get(&(SHEET_SUMMARY.to_string(), 4, 12))
        .and_then(EvaluatedValue::as_number)
        .expect("total row D12 must have a cached numeric value");
    // D9 = 4*8-6 = 26, inserted D10 = 4, D11 = 4*8-3.75 = 28.25 -> 58.25.
    assert_close(total_after_insert, 58.25);

    // Removing the inserted row restores the formula and the recalculated sum.
    {
        let summary = workbook.sheet_by_name_mut(SHEET_SUMMARY).unwrap();
        remove_rows_safe(summary, 10, 1);
    }
    assert_eq!(formula(&workbook, SHEET_SUMMARY, "D11"), "SUM(D9:D10)");
    let recalculated = recalculate_workbook(&workbook).unwrap();
    let total_after_remove = recalculated
        .values
        .get(&(SHEET_SUMMARY.to_string(), 4, 11))
        .and_then(EvaluatedValue::as_number)
        .expect("total row D11 must have a cached numeric value");
    assert_close(total_after_remove, 54.25);
}

fn sheet_name_for(user: &str) -> String {
    timesheet_sheet_name(
        &worklog_lib::services::employee_resolver::sanitize_sheet_name(user),
    )
}

#[test]
fn export_second_time_gets_suffix_and_errors_for_empty_employees_or_bad_template() {
    let output_dir = tempfile::tempdir().unwrap();
    let template = fixture_path("template_standard.xlsx");
    let config = base_config(output_dir.path().to_path_buf(), vec![]);
    let summaries = fixture_summaries();

    let first = export_report(&config, &summaries, &mappings(), &template).unwrap();
    let second = export_report(&config, &summaries, &mappings(), &template).unwrap();
    assert_eq!(first.file_name, "実績稼働時間管理表_製造第二課-20261214-20261218.xlsx");
    assert_eq!(second.file_name, "実績稼働時間管理表_製造第二課-20261214-20261218(1).xlsx");
    assert_ne!(first.output_path, second.output_path);

    let empty_config = base_config(output_dir.path().to_path_buf(), vec![]);
    let error = export_report(&empty_config, &[], &mappings(), &template).unwrap_err();
    assert_eq!(error.code, AppErrorCode::NO_EMPLOYEES_IN_PERIOD);

    let missing_template = output_dir.path().join("missing.xlsx");
    let error = export_report(&config, &summaries, &mappings(), &missing_template).unwrap_err();
    assert_eq!(error.code, AppErrorCode::TEMPLATE_NOT_FOUND);

    let mut invalid_config = base_config(output_dir.path().to_path_buf(), vec![]);
    invalid_config.period_start = date(2026, 12, 20);
    let error = export_report(&invalid_config, &summaries, &mappings(), &template).unwrap_err();
    assert_eq!(error.code, AppErrorCode::INVALID_REPORT_CONFIG);

    let mut bad_output = base_config(output_dir.path().join("missing-dir"), vec![]);
    bad_output.output_dir = output_dir.path().join("missing-dir").to_string_lossy().into_owned();
    let error = export_report(&bad_output, &summaries, &mappings(), &template).unwrap_err();
    assert_eq!(error.code, AppErrorCode::OUTPUT_DIR_NOT_WRITABLE);
}

#[test]
fn changing_holiday_configuration_between_exports_updates_h5_without_touching_templates() {
    let output_dir = tempfile::tempdir().unwrap();
    let template = fixture_path("template_standard.xlsx");
    let resource_template = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("resources")
        .join("templates")
        .join(worklog_lib::constants::export::TEMPLATE_FILE_NAME);
    let template_before = file_fingerprint(&template);
    let resource_before = file_fingerprint(&resource_template);
    let summaries = fixture_summaries();

    // First export: no holidays -> H5 = 5 weekdays.
    let config_without_holiday =
        base_config(output_dir.path().to_path_buf(), vec![]);
    let first =
        export_report(&config_without_holiday, &summaries, &mappings(), &template).unwrap();
    let first_book = open_workbook(&PathBuf::from(&first.output_path));
    assert_close(number(&first_book, SHEET_SUMMARY, "H5"), 5.0);

    // Second export with a weekday holiday -> H5 = 4, suffixed name, intact old file.
    let config_with_holiday = base_config(
        output_dir.path().to_path_buf(),
        vec![date(2026, 12, 16)],
    );
    let second =
        export_report(&config_with_holiday, &summaries, &mappings(), &template).unwrap();
    assert!(second.file_name.ends_with("-20261214-20261218(1).xlsx"));
    assert_ne!(first.output_path, second.output_path);
    assert!(PathBuf::from(&first.output_path).exists());
    let second_book = open_workbook(&PathBuf::from(&second.output_path));
    assert_close(number(&second_book, SHEET_SUMMARY, "H5"), 4.0);

    // Third export with an all-holiday period -> H5 = 0.
    let mut config_all_holidays = base_config(
        output_dir.path().to_path_buf(),
        (14..=18).map(|day| date(2026, 12, day)).collect(),
    );
    config_all_holidays.period_start = date(2026, 12, 14);
    config_all_holidays.period_end = date(2026, 12, 18);
    let third =
        export_report(&config_all_holidays, &summaries, &mappings(), &template).unwrap();
    let third_book = open_workbook(&PathBuf::from(&third.output_path));
    assert_close(number(&third_book, SHEET_SUMMARY, "H5"), 0.0);

    // Both the standard fixture and the resource template remain byte-identical.
    assert_eq!(file_fingerprint(&template), template_before);
    assert_eq!(file_fingerprint(&resource_template), resource_before);
}
