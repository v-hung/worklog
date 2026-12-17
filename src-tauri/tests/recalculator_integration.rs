//! Integration tests for the formula parser/recalculator across sheets.

use umya_spreadsheet::new_file;
use worklog_lib::constants::excel_layout::formulas::{
    dashboard_team_alert_formula, dashboard_team_summary_formulas,
    summary_d_formula, summary_e_formula, summary_i_formula, summary_k_formula,
    summary_m_formula, summary_total_m_formula, summary_total_sum_formula,
    timesheet_day_total_recorded_formula, timesheet_day_work_formula,
    timesheet_total_sum_formulas,
};
use worklog_lib::constants::sheets::{SHEET_DASHBOARD, SHEET_SUMMARY};
use worklog_lib::error::AppErrorCode;
use worklog_lib::excel::formula_ast::parse_formula;
use worklog_lib::excel::recalculator::{recalculate_workbook, EvaluatedValue};
use worklog_lib::excel::workbook_utils::{insert_rows_safe, remove_rows_safe};

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 1e-9,
        "expected {expected}, got {actual}"
    );
}

fn number_at(
    output: &worklog_lib::excel::recalculator::RecalcOutput,
    sheet: &str,
    col: u32,
    row: u32,
) -> f64 {
    output
        .values
        .get(&(sheet.to_string(), col, row))
        .and_then(EvaluatedValue::as_number)
        .unwrap_or_else(|| panic!("missing numeric value for {sheet}!({col},{row})"))
}

#[test]
fn cross_sheet_chain_timesheet_summary_dashboard_matches_hand_calculation() {
    let mut book = new_file();
    book.set_sheet_name(0, SHEET_SUMMARY).unwrap();
    book.new_sheet("TimeSheet_UserA").unwrap();
    book.new_sheet(SHEET_DASHBOARD).unwrap();

    // Timesheet with 2 workdays: 8+1 = 9, 4+0.5 = 4.5 -> totals 13/13.5
    {
        let ts = book.sheet_by_name_mut("TimeSheet_UserA").unwrap();
        ts.cell_mut("D6").set_value_number(8.0);
        ts.cell_mut("E6").set_value_number(1.0);
        ts.cell_mut("F6").set_value_number(0.0);
        ts.cell_mut("G6").set_value_number(0.0);
        ts.cell_mut("H6").set_formula(timesheet_day_work_formula(6));
        ts.cell_mut("I6").set_formula(timesheet_day_total_recorded_formula(6));
        ts.cell_mut("D7").set_value_number(4.0);
        ts.cell_mut("E7").set_value_number(0.5);
        ts.cell_mut("F7").set_value_number(0.0);
        ts.cell_mut("G7").set_value_number(0.25);
        ts.cell_mut("H7").set_formula(timesheet_day_work_formula(7));
        ts.cell_mut("I7").set_formula(timesheet_day_total_recorded_formula(7));
        ts.cell_mut("A8").set_value("合計");
        for (column, formula) in timesheet_total_sum_formulas(8) {
            let col = match column {
                "D" => 4,
                "E" => 5,
                "F" => 6,
                "G" => 7,
                "H" => 8,
                "I" => 9,
                _ => unreachable!(),
            };
            ts.cell_mut((col, 8)).set_formula(formula);
        }
    }

    // Summary metadata.
    {
        let summary = book.sheet_by_name_mut(SHEET_SUMMARY).unwrap();
        summary.cell_mut("H5").set_value_number(10.0);
        summary.cell_mut("C5").set_value_number(8.0);
        summary.cell_mut("M5").set_value_number(0.75);
        // Leave hours = max(0,8-9)+max(0,8-4.5)=3.5
        summary.cell_mut("D9").set_formula(summary_d_formula(9, 3.5));
        summary.cell_mut("E9").set_formula(summary_e_formula(9, "TimeSheet_UserA", 8));
        summary.cell_mut("I9").set_formula(summary_i_formula(9));
        summary.cell_mut("K9").set_formula(summary_k_formula(9));
        summary.cell_mut("M9").set_formula(summary_m_formula(9));
        summary.cell_mut("D10").set_formula(summary_total_sum_formula("D", 10));
        summary.cell_mut("I10").set_formula(summary_total_sum_formula("I", 10));
        summary.cell_mut("M10").set_formula(summary_total_m_formula(10));
    }

    // Dashboard team row references summary total row 10.
    {
        let dash = book.sheet_by_name_mut(SHEET_DASHBOARD).unwrap();
        for (column, formula) in dashboard_team_summary_formulas(10) {
            let col = match column {
                "A" => 1,
                "B" => 2,
                "C" => 3,
                "D" => 4,
                "E" => 5,
                "F" => 6,
                "G" => 7,
                "H" => 8,
                _ => unreachable!(),
            };
            dash.cell_mut((col, 6)).set_formula(formula);
        }
        dash.cell_mut("I6")
            .set_formula(dashboard_team_alert_formula(10));
    }

    let output = recalculate_workbook(&book).unwrap();
    assert!(output.recalculated_cells >= 15);

    // Timesheet totals.
    assert_close(number_at(&output, "TimeSheet_UserA", 4, 8), 12.0);
    assert_close(number_at(&output, "TimeSheet_UserA", 5, 8), 1.5);
    assert_close(number_at(&output, "TimeSheet_UserA", 8, 8), 13.5);
    assert_close(number_at(&output, "TimeSheet_UserA", 9, 8), 13.75);

    // Summary: D = 10*8-3.5 = 76.5; E references TimeSheet D total (12);
    // I = E+F+G = 12 (F/G are blank in this fixture); K = 12/76.5.
    assert_close(number_at(&output, SHEET_SUMMARY, 4, 9), 76.5);
    assert_close(number_at(&output, SHEET_SUMMARY, 9, 9), 12.0);
    assert_close(number_at(&output, SHEET_SUMMARY, 11, 9), 12.0 / 76.5);
    // K9 ~0.156 < M5 0.75 -> warning text.
    assert_eq!(
        output.values.get(&(SHEET_SUMMARY.to_string(), 13, 9)),
        Some(&EvaluatedValue::Text("【要警戒 / Cảnh báo】".to_string()))
    );
    // Total row M = "1 要警戒 / 0 要注意".
    assert_eq!(
        output.values.get(&(SHEET_SUMMARY.to_string(), 13, 10)),
        Some(&EvaluatedValue::Text("1 要警戒 / 0 要注意".to_string()))
    );

    // Dashboard team row A6 = summary D10 (76.5), F6 = summary I10 (12), I6 = 1.
    assert_close(number_at(&output, SHEET_DASHBOARD, 1, 6), 76.5);
    assert_close(number_at(&output, SHEET_DASHBOARD, 6, 6), 12.0);
    assert_close(number_at(&output, SHEET_DASHBOARD, 9, 6), 1.0);
}

#[test]
fn dynamic_sum_range_follows_inserted_and_removed_data_rows() {
    let mut book = new_file();
    book.set_sheet_name(0, SHEET_SUMMARY).unwrap();
    {
        let summary = book.sheet_by_name_mut(SHEET_SUMMARY).unwrap();
        summary.cell_mut("D9").set_value_number(10.0);
        summary.cell_mut("D10").set_value_number(20.0);
        let total_formula = summary_total_sum_formula("D", 11);
        summary
            .cell_mut("D11")
            .set_formula(total_formula.trim_start_matches('=').to_string());
    }

    let initial = recalculate_workbook(&book).unwrap();
    assert_close(number_at(&initial, SHEET_SUMMARY, 4, 11), 30.0);

    // Insert a data row before the old last data row; the SUM range expands to
    // D9:D11 and the total moves to row 12.
    {
        let summary = book.sheet_by_name_mut(SHEET_SUMMARY).unwrap();
        insert_rows_safe(summary, 10, 1);
        summary.cell_mut("D10").set_value_number(5.0);
        assert_eq!(
            summary
                .cell("D12")
                .map(|cell| cell.formula().to_string())
                .unwrap_or_default(),
            "SUM(D9:D11)"
        );
    }
    let after_insert = recalculate_workbook(&book).unwrap();
    assert_close(number_at(&after_insert, SHEET_SUMMARY, 4, 12), 35.0);

    // Removing the inserted row shrinks the formula back to SUM(D9:D10).
    {
        let summary = book.sheet_by_name_mut(SHEET_SUMMARY).unwrap();
        remove_rows_safe(summary, 10, 1);
        assert_eq!(
            summary
                .cell("D11")
                .map(|cell| cell.formula().to_string())
                .unwrap_or_default(),
            "SUM(D9:D10)"
        );
    }
    let after_remove = recalculate_workbook(&book).unwrap();
    assert_close(number_at(&after_remove, SHEET_SUMMARY, 4, 11), 30.0);
}

#[test]
fn detects_cycle_and_unsupported_function_across_sheets() {
    let mut book = new_file();
    book.set_sheet_name(0, SHEET_SUMMARY).unwrap();
    book.new_sheet("TimeSheet_A").unwrap();
    book.new_sheet(SHEET_DASHBOARD).unwrap();
    book.sheet_by_name_mut(SHEET_DASHBOARD)
        .unwrap()
        .cell_mut("A1")
        .set_formula("=実績稼働時間!A2");
    book.sheet_by_name_mut(SHEET_SUMMARY)
        .unwrap()
        .cell_mut("A2")
        .set_formula("=集計_Dashboard!A1");
    let error = recalculate_workbook(&book).unwrap_err();
    assert_eq!(error.code, AppErrorCode::RECALCULATION_FAILED);

    let mut book = new_file();
    book.set_sheet_name(0, SHEET_SUMMARY).unwrap();
    book.sheet_by_name_mut(SHEET_SUMMARY)
        .unwrap()
        .cell_mut("A1")
        .set_formula("=TODAY()");
    let error = recalculate_workbook(&book).unwrap_err();
    assert_eq!(error.code, AppErrorCode::FORMULA_UNSUPPORTED);

    // The parser accepts quoted formulas through parse_formula directly.
    assert!(parse_formula("='TimeSheet_Team A'!$D$22+1").is_ok());
}
