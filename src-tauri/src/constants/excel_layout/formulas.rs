//! Formula builders for `実績稼働時間`, `TimeSheet_<short>` and `集計_Dashboard`.
//!
//! All cell/row/column/sheet coordinates are referenced from the constants in
//! `constants::excel_layout::{summary,timesheet,dashboard}` and
//! `constants::sheets`; formulas in writers must go through these builders.

use crate::constants::excel_layout::dashboard::*;
use crate::constants::excel_layout::summary::*;
use crate::constants::excel_layout::timesheet::*;
use crate::constants::sheets::{SHEET_DASHBOARD, SHEET_SUMMARY};
use crate::constants::status::{
    CAUTION_KEYWORD, CAUTION_LABEL_COUNT, CAUTION_THRESHOLD, STATUS_CAUTION, STATUS_GOOD,
    STATUS_WARNING, WARN_KEYWORD, WARN_LABEL_COUNT,
};

// ---------------------------------------------------------------------------
// General reference helpers
// ---------------------------------------------------------------------------

/// Build a safe Excel sheet reference prefix (without the `!`).
///
/// Simple Japanese/ASCII names with letters, digits and underscores (for
/// example `実績稼働時間`, `集計_Dashboard`, `TimeSheet_HungNV`) stay unquoted
/// to match template formulas. Names containing spaces, punctuation, starting
/// with a digit, or looking like a cell address are quoted and internal single
/// quotes are escaped.
pub fn sheet_ref(sheet_name: &str) -> String {
    let needs_quote = sheet_name.is_empty()
        || sheet_name
            .chars()
            .any(|ch| !(ch.is_alphanumeric() || ch == '_'))
        || sheet_name
            .chars()
            .next()
            .is_some_and(|ch| ch.is_ascii_digit())
        || looks_like_cell_address(sheet_name);

    if needs_quote {
        format!("'{}'", sheet_name.replace('\'', "''"))
    } else {
        sheet_name.to_string()
    }
}

fn looks_like_cell_address(text: &str) -> bool {
    let mut chars = text.chars();
    let mut has_letter = false;
    let mut has_digit = false;
    for ch in chars.by_ref() {
        if ch.is_ascii_alphabetic() {
            has_letter = true;
        } else if ch.is_ascii_digit() {
            has_digit = true;
            break;
        } else {
            return false;
        }
    }
    has_letter
        && has_digit
        && chars.all(|ch| ch.is_ascii_digit())
        && text.len() <= 4
}

/// Convert a plain cell address such as `H5` into an absolute reference `$H$5`.
pub fn absolute_ref(cell: &str) -> String {
    let mut letters = String::new();
    let mut digits = String::new();
    for ch in cell.chars() {
        match ch {
            '$' => {}
            ch if ch.is_ascii_alphabetic() => letters.push(ch),
            ch if ch.is_ascii_digit() => digits.push(ch),
            _ => {}
        }
    }
    format!("${letters}${digits}")
}

/// Build a cell reference from a column letter and 1-based row: `D9`.
pub fn cell_ref(column: &str, row: u32) -> String {
    format!("{column}{row}")
}

/// Build a same-sheet range reference from a column letter and row bounds.
pub fn range_ref(column: &str, start_row: u32, end_row: u32) -> String {
    format!("{column}{start_row}:{column}{end_row}")
}

/// Format a numeric value for embedding in a formula: round half-up to four
/// decimals, strip trailing zeros and avoid `-0`.
pub fn format_formula_number(value: f64) -> String {
    if !value.is_finite() {
        return "0".to_string();
    }
    let rounded = (value * 10_000.0).round() / 10_000.0;
    let rounded = if rounded == 0.0 { 0.0 } else { rounded };
    let mut text = format!("{rounded:.4}");
    while text.contains('.') && text.ends_with('0') {
        text.pop();
    }
    if text.ends_with('.') {
        text.pop();
    }
    if text == "-0" {
        text = "0".to_string();
    }
    text
}

fn escape_formula_string(value: &str) -> String {
    value.replace('"', "\"\"")
}

/// Build a total-row `SUM` formula that spans from the first data row to the
/// row immediately above `total_row`: `=SUM({col}{first}:{col}{total-1})`.
pub fn sum_above_formula(column: &str, first_data_row: u32, total_row: u32) -> String {
    let last_row = total_row.saturating_sub(1);
    format!(
        "=SUM({})",
        range_ref(column, first_data_row, last_row)
    )
}

// ---------------------------------------------------------------------------
// Summary sheet `実績稼働時間` — employee rows D–M
// ---------------------------------------------------------------------------

/// `D{r}`: `=$H$5*$C$5-{leave}` (leave hours shortfall).
pub fn summary_d_formula(_row: u32, leave_hours: f64) -> String {
    format!(
        "={}*{}-{}",
        absolute_ref(SUMMARY_STANDARD_DAYS_CELL),
        absolute_ref(SUMMARY_DAILY_BASE_CELL),
        format_formula_number(leave_hours)
    )
}

/// `E{r}`: absolute cross-sheet ref to the main-work total row of the timesheet.
pub fn summary_e_formula(
    _row: u32,
    timesheet_sheet: &str,
    timesheet_total_row: u32,
) -> String {
    format!(
        "={}!${}${}",
        sheet_ref(timesheet_sheet),
        TIMESHEET_COL_MAIN,
        timesheet_total_row
    )
}

/// `F{r}`: absolute cross-sheet ref to the support total row of the timesheet.
pub fn summary_f_formula(
    _row: u32,
    timesheet_sheet: &str,
    timesheet_total_row: u32,
) -> String {
    format!(
        "={}!${}${}",
        sheet_ref(timesheet_sheet),
        TIMESHEET_COL_SUPPORT,
        timesheet_total_row
    )
}

/// `G{r}`: absolute cross-sheet ref to the overtime total row of the timesheet.
pub fn summary_g_formula(
    _row: u32,
    timesheet_sheet: &str,
    timesheet_total_row: u32,
) -> String {
    format!(
        "={}!${}${}",
        sheet_ref(timesheet_sheet),
        TIMESHEET_COL_OT,
        timesheet_total_row
    )
}

/// `H{r}`: absolute cross-sheet ref to the waiting total row of the timesheet.
pub fn summary_h_formula(
    _row: u32,
    timesheet_sheet: &str,
    timesheet_total_row: u32,
) -> String {
    format!(
        "={}!${}${}",
        sheet_ref(timesheet_sheet),
        TIMESHEET_COL_WAITING,
        timesheet_total_row
    )
}

/// `I{r}`: `=E{r}+F{r}+G{r}` (actual work hours).
pub fn summary_i_formula(row: u32) -> String {
    format!(
        "={c_main}{row}+{c_support}{row}+{c_ot}{row}",
        c_main = SUMMARY_COL_MAIN,
        c_support = SUMMARY_COL_SUPPORT,
        c_ot = SUMMARY_COL_OT,
    )
}

/// `J{r}`: `=I{r}/$C$5` (actual work days).
pub fn summary_j_formula(row: u32) -> String {
    format!(
        "={}{row}/{}",
        SUMMARY_COL_WORK,
        absolute_ref(SUMMARY_DAILY_BASE_CELL)
    )
}

/// `K{r}`: `=IF((D{r})>0,I{r}/(D{r}),0)`.
pub fn summary_k_formula(row: u32) -> String {
    format!(
        "=IF(({c_std}{row})>0,{c_work}{row}/({c_std}{row}),0)",
        c_std = SUMMARY_COL_STD_HOURS,
        c_work = SUMMARY_COL_WORK,
    )
}

/// `M{r}`: status evaluation formula using `M5`, `CAUTION_THRESHOLD` and status texts.
pub fn summary_m_formula(row: u32) -> String {
    let warning = escape_formula_string(STATUS_WARNING);
    let caution = escape_formula_string(STATUS_CAUTION);
    let good = escape_formula_string(STATUS_GOOD);
    format!(
        "=IF({c_rate}{row}<{threshold_cell},\"{warning}\",IF(OR({c_rate}{row}<{caution_threshold}),\"{caution}\",\"{good}\"))",
        c_rate = SUMMARY_COL_RATE,
        threshold_cell = absolute_ref(SUMMARY_WARNING_THRESHOLD_CELL),
        caution_threshold = format_formula_number(CAUTION_THRESHOLD),
    )
}

// ---------------------------------------------------------------------------
// Summary sheet `実績稼働時間` — total row
// ---------------------------------------------------------------------------

/// Total row `SUM` formula for a given column (`D{t}`..`J{t}`): `=SUM(D9:D{t-1})`.
pub fn summary_total_sum_formula(column: &str, total_row: u32) -> String {
    sum_above_formula(column, SUMMARY_FIRST_EMPLOYEE_ROW, total_row)
}

/// `K{t}`: `=IF((D{t}+G{t})>0,I{t}/(D{t}+G{t}),0)`.
pub fn summary_total_k_formula(total_row: u32) -> String {
    format!(
        "=IF(({std}{row}+{ot}{row})>0,{work}{row}/({std}{row}+{ot}{row}),0)",
        std = SUMMARY_COL_STD_HOURS,
        ot = SUMMARY_COL_OT,
        work = SUMMARY_COL_WORK,
        row = total_row,
    )
}

/// `M{t}`: COUNTIF summary of warning/caution status counts.
pub fn summary_total_m_formula(total_row: u32) -> String {
    let last_row = total_row.saturating_sub(1);
    let status_range = range_ref(
        SUMMARY_COL_STATUS,
        SUMMARY_FIRST_EMPLOYEE_ROW,
        last_row,
    );
    format!(
        "=COUNTIF({status_range},\"*{WARN_KEYWORD}*\")&\" {WARN_LABEL_COUNT} \"&COUNTIF({status_range},\"*{CAUTION_KEYWORD}*\")&\" {CAUTION_LABEL_COUNT}\""
    )
}

// ---------------------------------------------------------------------------
// TimeSheet_<short> — day rows and total row
// ---------------------------------------------------------------------------

/// `H{r}`: `=D{r}+E{r}+F{r}` (actual work hours).
pub fn timesheet_day_work_formula(row: u32) -> String {
    format!(
        "={c_main}{row}+{c_support}{row}+{c_ot}{row}",
        c_main = TIMESHEET_COL_MAIN,
        c_support = TIMESHEET_COL_SUPPORT,
        c_ot = TIMESHEET_COL_OT,
    )
}

/// `I{r}`: `=D{r}+E{r}+F{r}+G{r}` (total recorded hours).
pub fn timesheet_day_total_recorded_formula(row: u32) -> String {
    format!(
        "={c_main}{row}+{c_support}{row}+{c_ot}{row}+{c_wait}{row}",
        c_main = TIMESHEET_COL_MAIN,
        c_support = TIMESHEET_COL_SUPPORT,
        c_ot = TIMESHEET_COL_OT,
        c_wait = TIMESHEET_COL_WAITING,
    )
}

/// Columns summed on the TimeSheet total row (`D`..`I`).
pub const TIMESHEET_TOTAL_SUM_COLUMNS: [&str; 6] = [
    TIMESHEET_COL_MAIN,
    TIMESHEET_COL_SUPPORT,
    TIMESHEET_COL_OT,
    TIMESHEET_COL_WAITING,
    TIMESHEET_COL_WORK,
    TIMESHEET_COL_TOTAL_RECORDED,
];

/// Total row `SUM` formula for a TimeSheet column: `=SUM(D6:D{t-1})`.
pub fn timesheet_total_sum_formula(column: &str, total_row: u32) -> String {
    sum_above_formula(column, TIMESHEET_FIRST_DAY_ROW, total_row)
}

/// Total row D–I `SUM` formulas.
pub fn timesheet_total_sum_formulas(total_row: u32) -> [(&'static str, String); 6] {
    TIMESHEET_TOTAL_SUM_COLUMNS.map(|column| {
        (
            column,
            timesheet_total_sum_formula(column, total_row),
        )
    })
}

// ---------------------------------------------------------------------------
// Dashboard sheet `集計_Dashboard`
// ---------------------------------------------------------------------------

/// Mapping from Dashboard team-summary columns A..H to Summary columns D..K.
const DASHBOARD_TEAM_SUMMARY_MAP: [(&str, &str); 8] = [
    (DASHBOARD_MEMBER_COL_MEMBER, SUMMARY_COL_STD_HOURS),
    (DASHBOARD_MEMBER_COL_ROLE, SUMMARY_COL_MAIN),
    (DASHBOARD_MEMBER_COL_MAIN, SUMMARY_COL_SUPPORT),
    (DASHBOARD_MEMBER_COL_SUPPORT, SUMMARY_COL_OT),
    (DASHBOARD_MEMBER_COL_OT, SUMMARY_COL_WAITING),
    (DASHBOARD_MEMBER_COL_WAITING, SUMMARY_COL_WORK),
    (DASHBOARD_MEMBER_COL_WORK, SUMMARY_COL_MD),
    (DASHBOARD_MEMBER_COL_MD, SUMMARY_COL_RATE),
];

/// `A6:H6`: reference to the actual Summary total row.
pub fn dashboard_team_summary_formula(column: &str, summary_total_row: u32) -> Option<String> {
    let (_, summary_column) = DASHBOARD_TEAM_SUMMARY_MAP
        .iter()
        .find(|(dashboard_column, _)| *dashboard_column == column)?;
    Some(format!(
        "={}!{}{}",
        sheet_ref(SHEET_SUMMARY),
        summary_column,
        summary_total_row
    ))
}

/// All `A6:H6` formulas mapped by Dashboard column letter.
pub fn dashboard_team_summary_formulas(
    summary_total_row: u32,
) -> [(&'static str, String); 8] {
    DASHBOARD_TEAM_SUMMARY_MAP.map(|(dashboard_column, summary_column)| {
        (
            dashboard_column,
            format!(
                "={}!{}{}",
                sheet_ref(SHEET_SUMMARY),
                summary_column,
                summary_total_row
            ),
        )
    })
}

/// `I6`: warning count via COUNTIF on the Summary status range.
pub fn dashboard_team_alert_formula(summary_total_row: u32) -> String {
    let last_row = summary_total_row.saturating_sub(1);
    let status_range = range_ref(
        SUMMARY_COL_STATUS,
        SUMMARY_FIRST_EMPLOYEE_ROW,
        last_row,
    );
    format!(
        "=COUNTIF({}!{status_range},\"*{WARN_KEYWORD}*\")",
        sheet_ref(SHEET_SUMMARY)
    )
}

/// Mapping from Dashboard member columns A..I to Summary columns B,C,E,F,G,H,I,J,K.
const DASHBOARD_MEMBER_SUMMARY_MAP: [(&str, &str); 9] = [
    (DASHBOARD_MEMBER_COL_MEMBER, SUMMARY_COL_MEMBER),
    (DASHBOARD_MEMBER_COL_ROLE, SUMMARY_COL_ROLE),
    (DASHBOARD_MEMBER_COL_MAIN, SUMMARY_COL_MAIN),
    (DASHBOARD_MEMBER_COL_SUPPORT, SUMMARY_COL_SUPPORT),
    (DASHBOARD_MEMBER_COL_OT, SUMMARY_COL_OT),
    (DASHBOARD_MEMBER_COL_WAITING, SUMMARY_COL_WAITING),
    (DASHBOARD_MEMBER_COL_WORK, SUMMARY_COL_WORK),
    (DASHBOARD_MEMBER_COL_MD, SUMMARY_COL_MD),
    (DASHBOARD_MEMBER_COL_RATE, SUMMARY_COL_RATE),
];

/// Member row formula in Dashboard: reference the matching Summary employee row.
pub fn dashboard_member_formula(column: &str, summary_row: u32) -> Option<String> {
    let (_, summary_column) = DASHBOARD_MEMBER_SUMMARY_MAP
        .iter()
        .find(|(dashboard_column, _)| *dashboard_column == column)?;
    Some(format!(
        "={}!{}{}",
        sheet_ref(SHEET_SUMMARY),
        summary_column,
        summary_row
    ))
}

/// All Dashboard member row formulas (`A..I`) for one Summary employee row.
pub fn dashboard_member_formulas(summary_row: u32) -> [(&'static str, String); 9] {
    DASHBOARD_MEMBER_SUMMARY_MAP.map(|(dashboard_column, summary_column)| {
        (
            dashboard_column,
            format!(
                "={}!{}{}",
                sheet_ref(SHEET_SUMMARY),
                summary_column,
                summary_row
            ),
        )
    })
}

/// Chart series value range: `集計_Dashboard!$C$10:$C${lastMemberRow}`.
pub fn dashboard_chart_series_range(last_member_row: u32) -> String {
    format!(
        "{}!${}${}:${}${}",
        sheet_ref(SHEET_DASHBOARD),
        DASHBOARD_CHART_SERIES_COL,
        DASHBOARD_FIRST_MEMBER_ROW,
        DASHBOARD_CHART_SERIES_COL,
        last_member_row
    )
}

/// Chart category range: `集計_Dashboard!$A$10:$A${lastMemberRow}`.
pub fn dashboard_chart_category_range(last_member_row: u32) -> String {
    format!(
        "{}!${}${}:${}${}",
        sheet_ref(SHEET_DASHBOARD),
        DASHBOARD_CHART_CATEGORY_COL,
        DASHBOARD_FIRST_MEMBER_ROW,
        DASHBOARD_CHART_CATEGORY_COL,
        last_member_row
    )
}

/// Chart series-name reference: `集計_Dashboard!$C$9`.
pub fn dashboard_chart_series_name_ref() -> String {
    format!(
        "{}!{}",
        sheet_ref(SHEET_DASHBOARD),
        absolute_ref(DASHBOARD_CHART_SERIES_NAME_CELL)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sheet_ref_quotes_only_when_required() {
        assert_eq!(sheet_ref("実績稼働時間"), "実績稼働時間");
        assert_eq!(sheet_ref("集計_Dashboard"), "集計_Dashboard");
        assert_eq!(sheet_ref("TimeSheet_HungNV"), "TimeSheet_HungNV");
        assert_eq!(sheet_ref("データ2026"), "データ2026");

        assert_eq!(sheet_ref(""), "''");
        assert_eq!(sheet_ref("Sheet 1"), "'Sheet 1'");
        assert_eq!(sheet_ref("O'Brien"), "'O''Brien'");
        assert_eq!(sheet_ref("1Sheet"), "'1Sheet'");
        assert_eq!(sheet_ref("2026年"), "'2026年'");
        assert_eq!(sheet_ref("A1"), "'A1'");
        assert_eq!(sheet_ref("AB12"), "'AB12'");
        assert_eq!(sheet_ref("Sheet-1"), "'Sheet-1'");
        assert_eq!(sheet_ref("Sheet.1"), "'Sheet.1'");
    }

    #[test]
    fn reference_helpers_build_expected_text() {
        assert_eq!(absolute_ref("H5"), "$H$5");
        assert_eq!(absolute_ref("$H$5"), "$H$5");
        assert_eq!(absolute_ref("M5"), "$M$5");
        assert_eq!(cell_ref("M", 12), "M12");
        assert_eq!(range_ref("M", 9, 18), "M9:M18");
    }

    #[test]
    fn format_formula_number_handles_precision_and_edge_cases() {
        assert_eq!(format_formula_number(0.0), "0");
        assert_eq!(format_formula_number(-0.0), "0");
        assert_eq!(format_formula_number(8.0), "8");
        assert_eq!(format_formula_number(1.5), "1.5");
        assert_eq!(format_formula_number(1.23456), "1.2346");
        assert_eq!(format_formula_number(0.00004), "0");
        assert_eq!(format_formula_number(1234.5), "1234.5");
        assert_eq!(format_formula_number(f64::NAN), "0");
        assert_eq!(format_formula_number(f64::INFINITY), "0");
        assert_eq!(format_formula_number(f64::NEG_INFINITY), "0");
    }

    #[test]
    fn summary_employee_formulas_match_contract() {
        assert_eq!(summary_d_formula(9, 1.5), "=$H$5*$C$5-1.5");
        assert_eq!(summary_d_formula(12, 0.0), "=$H$5*$C$5-0");
        assert_eq!(summary_d_formula(9, 8.0), "=$H$5*$C$5-8");

        assert_eq!(
            summary_e_formula(9, "TimeSheet_HungNV", 22),
            "=TimeSheet_HungNV!$D$22"
        );
        assert_eq!(
            summary_f_formula(9, "TimeSheet_HungNV", 22),
            "=TimeSheet_HungNV!$E$22"
        );
        assert_eq!(
            summary_g_formula(9, "TimeSheet_HungNV", 22),
            "=TimeSheet_HungNV!$F$22"
        );
        assert_eq!(
            summary_h_formula(9, "TimeSheet_HungNV", 22),
            "=TimeSheet_HungNV!$G$22"
        );
        assert_eq!(
            summary_e_formula(10, "TimeSheet_AnhQTV", 37),
            "=TimeSheet_AnhQTV!$D$37"
        );
        assert_eq!(
            summary_e_formula(9, "TimeSheet_Team A", 22),
            "='TimeSheet_Team A'!$D$22"
        );
        assert_eq!(
            summary_e_formula(9, "O'Brien", 22),
            "='O''Brien'!$D$22"
        );

        assert_eq!(summary_i_formula(9), "=E9+F9+G9");
        assert_eq!(summary_j_formula(9), "=I9/$C$5");
        assert_eq!(summary_k_formula(9), "=IF((D9)>0,I9/(D9),0)");
        assert_eq!(
            summary_m_formula(9),
            r#"=IF(K9<$M$5,"【要警戒 / Cảnh báo】",IF(OR(K9<0.85),"【要注意 / Lưu ý】","【健全 / Tốt】"))"#
        );
    }

    #[test]
    fn sum_above_formula_spans_first_data_row_to_row_above_total() {
        assert_eq!(
            sum_above_formula("D", SUMMARY_FIRST_EMPLOYEE_ROW, 12),
            "=SUM(D9:D11)"
        );
        assert_eq!(
            sum_above_formula("D", SUMMARY_FIRST_EMPLOYEE_ROW, 19),
            "=SUM(D9:D18)"
        );
        assert_eq!(
            sum_above_formula("D", TIMESHEET_FIRST_DAY_ROW, 30),
            "=SUM(D6:D29)"
        );
        assert_eq!(
            sum_above_formula("I", TIMESHEET_FIRST_DAY_ROW, 10),
            "=SUM(I6:I9)"
        );

        for total_row in [10_u32, 11, 20, 37] {
            let expected_last = total_row - 1;
            assert_eq!(
                sum_above_formula("D", TIMESHEET_FIRST_DAY_ROW, total_row),
                format!("=SUM(D6:D{expected_last})")
            );
            assert_eq!(
                sum_above_formula("D", SUMMARY_FIRST_EMPLOYEE_ROW, total_row),
                format!("=SUM(D9:D{expected_last})")
            );
        }

        // Formula must follow total_row dynamically rather than a fixed range.
        assert_ne!(
            sum_above_formula("D", TIMESHEET_FIRST_DAY_ROW, 30),
            sum_above_formula("D", TIMESHEET_FIRST_DAY_ROW, 31)
        );
        assert!(!sum_above_formula("D", TIMESHEET_FIRST_DAY_ROW, 25).contains("D28"));
    }

    #[test]
    fn summary_total_formulas_use_dynamic_ranges() {
        assert_eq!(summary_total_sum_formula("D", 19), "=SUM(D9:D18)");
        assert_eq!(summary_total_sum_formula("J", 10), "=SUM(J9:J9)");
        assert_eq!(summary_total_sum_formula("M", 12), "=SUM(M9:M11)");
        assert_eq!(
            summary_total_k_formula(19),
            "=IF((D19+G19)>0,I19/(D19+G19),0)"
        );
        assert_eq!(
            summary_total_m_formula(19),
            r#"=COUNTIF(M9:M18,"*要警戒*")&" 要警戒 / "&COUNTIF(M9:M18,"*要注意*")&" 要注意""#
        );
    }

    #[test]
    fn timesheet_day_and_total_formulas_match_contract() {
        assert_eq!(timesheet_day_work_formula(6), "=D6+E6+F6");
        assert_eq!(timesheet_day_total_recorded_formula(6), "=D6+E6+F6+G6");
        assert_eq!(timesheet_day_work_formula(36), "=D36+E36+F36");
        assert_eq!(
            timesheet_day_total_recorded_formula(36),
            "=D36+E36+F36+G36"
        );

        assert_eq!(TIMESHEET_TOTAL_SUM_COLUMNS, ["D", "E", "F", "G", "H", "I"]);
        assert_eq!(timesheet_total_sum_formula("D", 30), "=SUM(D6:D29)");
        assert_eq!(timesheet_total_sum_formula("I", 30), "=SUM(I6:I29)");

        let formulas = timesheet_total_sum_formulas(30);
        assert_eq!(formulas.len(), TIMESHEET_TOTAL_SUM_COLUMNS.len());
        for (index, (column, formula)) in formulas.iter().enumerate() {
            assert_eq!(*column, TIMESHEET_TOTAL_SUM_COLUMNS[index]);
            assert_eq!(formula, &timesheet_total_sum_formula(*column, 30));
        }
    }

    #[test]
    fn dashboard_team_summary_formulas_reference_summary_total_row() {
        let expected = [
            ("A", "=実績稼働時間!D19"),
            ("B", "=実績稼働時間!E19"),
            ("C", "=実績稼働時間!F19"),
            ("D", "=実績稼働時間!G19"),
            ("E", "=実績稼働時間!H19"),
            ("F", "=実績稼働時間!I19"),
            ("G", "=実績稼働時間!J19"),
            ("H", "=実績稼働時間!K19"),
        ];
        for (column, formula) in expected {
            assert_eq!(
                dashboard_team_summary_formula(column, 19),
                Some(formula.to_string())
            );
        }
        assert_eq!(dashboard_team_summary_formula("I", 19), None);

        let all = dashboard_team_summary_formulas(19);
        assert_eq!(all.len(), expected.len());
        for (index, (column, formula)) in all.iter().enumerate() {
            assert_eq!(*column, expected[index].0);
            assert_eq!(formula.as_str(), expected[index].1);
        }

        assert_eq!(
            dashboard_team_alert_formula(19),
            r#"=COUNTIF(実績稼働時間!M9:M18,"*要警戒*")"#
        );
    }

    #[test]
    fn dashboard_member_formulas_reference_summary_employee_rows() {
        let mapping = [
            ("A", "B"),
            ("B", "C"),
            ("C", "E"),
            ("D", "F"),
            ("E", "G"),
            ("F", "H"),
            ("G", "I"),
            ("H", "J"),
            ("I", "K"),
        ];
        for (dashboard_column, summary_column) in mapping {
            assert_eq!(
                dashboard_member_formula(dashboard_column, 9),
                Some(format!("=実績稼働時間!{summary_column}9"))
            );
        }
        assert_eq!(dashboard_member_formula("J", 9), None);

        let all = dashboard_member_formulas(12);
        assert_eq!(all.len(), mapping.len());
        for (index, (dashboard_column, summary_column)) in mapping.iter().enumerate() {
            assert_eq!(all[index].0, *dashboard_column);
            assert_eq!(
                all[index].1,
                format!("=実績稼働時間!{summary_column}12")
            );
        }
    }

    #[test]
    fn total_formulas_use_first_data_row_to_row_above_total_for_multiple_totals() {
        for total_row in [10_u32, 11, 12, 15, 20, 30, 37, 50] {
            let last_row = total_row - 1;
            for column in SUMMARY_TOTAL_SUM_COLUMNS {
                let formula = summary_total_sum_formula(column, total_row);
                assert_eq!(
                    formula,
                    sum_above_formula(column, SUMMARY_FIRST_EMPLOYEE_ROW, total_row)
                );
                assert_eq!(formula, format!("=SUM({column}9:{column}{last_row})"));
                assert!(!formula.contains("D28"));
                assert!(!formula.contains("D50"));
            }

            for (column, formula) in timesheet_total_sum_formulas(total_row) {
                assert_eq!(
                    formula,
                    sum_above_formula(column, TIMESHEET_FIRST_DAY_ROW, total_row)
                );
                assert_eq!(formula, format!("=SUM({column}6:{column}{last_row})"));
                // Legacy fixed endpoints (D6:D28) must never be emitted as a
                // constant; the range end is derived solely from total_row.
                assert_ne!(formula, format!("=SUM({column}6:{column}28)"));
            }

            let summary_status = summary_total_m_formula(total_row);
            assert!(summary_status.contains(&format!("COUNTIF(M9:M{last_row}")));
            assert!(!summary_status.contains("COUNTIF(M9:M28"));
            assert!(!summary_status.contains("COUNTIF(M9:M50"));

            let dashboard_status = dashboard_team_alert_formula(total_row);
            assert!(dashboard_status.contains(&format!("COUNTIF(実績稼働時間!M9:M{last_row}")));
            assert!(!dashboard_status.contains("M9:M28"));
            assert!(!dashboard_status.contains("M9:M50"));
        }
    }

    #[test]
    fn summary_employee_d_formula_keeps_h5_c5_leave_contract_for_every_row() {
        for row in [SUMMARY_FIRST_EMPLOYEE_ROW, 10, 12, 30, 50] {
            assert_eq!(
                summary_d_formula(row, 0.0),
                "=$H$5*$C$5-0",
                "row {row} must keep the same contract formula"
            );
            assert_eq!(
                summary_d_formula(row, 3.75),
                "=$H$5*$C$5-3.75",
                "row {row} must keep the same contract formula"
            );
            assert!(!summary_d_formula(row, 3.75).contains("D28"));
        }
    }

    #[test]
    fn dashboard_chart_ranges_are_dynamic() {
        assert_eq!(
            dashboard_chart_series_range(10),
            "集計_Dashboard!$C$10:$C$10"
        );
        assert_eq!(
            dashboard_chart_series_range(13),
            "集計_Dashboard!$C$10:$C$13"
        );
        assert_eq!(
            dashboard_chart_category_range(10),
            "集計_Dashboard!$A$10:$A$10"
        );
        assert_eq!(
            dashboard_chart_category_range(13),
            "集計_Dashboard!$A$10:$A$13"
        );
        assert_eq!(
            dashboard_chart_series_name_ref(),
            "集計_Dashboard!$C$9"
        );
    }
}
