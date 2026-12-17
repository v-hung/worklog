//! Sheet names and template sheet identifiers used by the exporter.
//!
//! Values mirror `contracts/excel-template-contract.md` section 1.

/// Summary sheet containing per-employee aggregated results.
pub const SHEET_SUMMARY: &str = "実績稼働時間";

/// Dashboard sheet containing team/member summaries and the chart.
pub const SHEET_DASHBOARD: &str = "集計_Dashboard";

/// Prefix for per-employee timesheet sheets: `TimeSheet_<short_name>`.
pub const SHEET_TIMESHEET_PREFIX: &str = "TimeSheet_";

/// Name of the sample timesheet sheet inside the template (same as the prefix).
pub const SHEET_TIMESHEET_TEMPLATE: &str = SHEET_TIMESHEET_PREFIX;

/// Sheets that must exist in a valid template workbook.
pub const REQUIRED_TEMPLATE_SHEETS: [&str; 3] = [
    SHEET_SUMMARY,
    SHEET_DASHBOARD,
    SHEET_TIMESHEET_TEMPLATE,
];

/// Maximum length of an Excel worksheet name.
pub const EXCEL_SHEET_NAME_MAX_LEN: usize = 31;

/// Characters that are forbidden inside Excel worksheet names.
pub const INVALID_SHEET_NAME_CHARS: [char; 7] = ['\\', '/', '?', '*', '[', ']', ':'];

/// Maximum length of an employee `short_name` so that
/// `TimeSheet_<short_name>` fits inside the 31-character Excel sheet limit.
pub const MAX_EMPLOYEE_SHORT_NAME_LEN: usize =
    EXCEL_SHEET_NAME_MAX_LEN - SHEET_TIMESHEET_PREFIX.len();

/// Build the per-employee timesheet sheet name `TimeSheet_<short_name>`.
pub fn timesheet_sheet_name(short_name: &str) -> String {
    format!("{SHEET_TIMESHEET_PREFIX}{short_name}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sheet_names_match_contract() {
        assert_eq!(SHEET_SUMMARY, "実績稼働時間");
        assert_eq!(SHEET_DASHBOARD, "集計_Dashboard");
        assert_eq!(SHEET_TIMESHEET_PREFIX, "TimeSheet_");
        assert_eq!(SHEET_TIMESHEET_TEMPLATE, "TimeSheet_");
        assert_eq!(SHEET_TIMESHEET_TEMPLATE, SHEET_TIMESHEET_PREFIX);
        assert_eq!(
            REQUIRED_TEMPLATE_SHEETS,
            [SHEET_SUMMARY, SHEET_DASHBOARD, SHEET_TIMESHEET_TEMPLATE]
        );
    }

    #[test]
    fn timesheet_sheet_name_uses_prefix_and_short_name() {
        assert_eq!(timesheet_sheet_name("HungNV"), "TimeSheet_HungNV");
        assert_eq!(timesheet_sheet_name("AnhQTV"), "TimeSheet_AnhQTV");
    }
}
