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

/// Build the per-employee timesheet sheet name `TimeSheet_<short_name>`.
pub fn timesheet_sheet_name(short_name: &str) -> String {
    format!("{SHEET_TIMESHEET_PREFIX}{short_name}")
}
