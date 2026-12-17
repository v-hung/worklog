//! Cell, row, column, merge and chart constants for sheet `集計_Dashboard`.
//!
//! Values mirror `contracts/excel-template-contract.md` section 4.1.

// --- Static cells and merge ranges -----------------------------------------

pub const DASHBOARD_TITLE_CELL: &str = "A1";
pub const DASHBOARD_TITLE_MERGE: &str = "A1:I1";
pub const DASHBOARD_SUBTITLE_CELL: &str = "A2";
pub const DASHBOARD_SUBTITLE_MERGE: &str = "A2:I2";
pub const DASHBOARD_TEAM_SECTION_MERGE: &str = "A4:I4";
pub const DASHBOARD_MEMBER_SECTION_MERGE: &str = "A8:I8";

// --- Rows -------------------------------------------------------------------

pub const DASHBOARD_TEAM_HEADER_ROW: u32 = 5;
pub const DASHBOARD_TEAM_SUMMARY_ROW: u32 = 6;
pub const DASHBOARD_MEMBER_HEADER_ROW: u32 = 9;
/// First member row; always starts at row 10.
pub const DASHBOARD_FIRST_MEMBER_ROW: u32 = 10;
/// Template member style row.
pub const DASHBOARD_TEMPLATE_MEMBER_STYLE_ROW: u32 = 10;
/// Contract placeholder for the dynamic last member row `9 + N`.
pub const DASHBOARD_MEMBER_LAST_ROW: &str = "9 + N";

/// Compute the dynamic last member row `9 + N` for `employee_count` members.
pub const fn dashboard_member_last_row(employee_count: u32) -> u32 {
    DASHBOARD_MEMBER_HEADER_ROW + employee_count
}

// --- Chart ------------------------------------------------------------------

/// Initial chart anchor cell in the template (`A12`).
pub const DASHBOARD_CHART_INITIAL_ANCHOR_CELL: &str = "A12";
/// Offset added to the last member row for the moved chart anchor: `A{last + 2}`.
pub const DASHBOARD_CHART_ANCHOR_ROW_OFFSET: u32 = 2;
/// Cell holding the series name (`C9`).
pub const DASHBOARD_CHART_SERIES_NAME_CELL: &str = "C9";
/// Column containing series values.
pub const DASHBOARD_CHART_SERIES_COL: &str = "C";
pub const DASHBOARD_CHART_SERIES_COL_INDEX: u32 = 3;
/// Column containing chart categories.
pub const DASHBOARD_CHART_CATEGORY_COL: &str = "A";
pub const DASHBOARD_CHART_CATEGORY_COL_INDEX: u32 = 1;
pub const DASHBOARD_CHART_INITIAL_SERIES_RANGE: &str = "C10:C10";
pub const DASHBOARD_CHART_INITIAL_CATEGORY_RANGE: &str = "A10:A10";

/// Compute the dynamic chart anchor row (1-based) `last_member_row + 2`.
pub const fn dashboard_chart_anchor_row(last_member_row: u32) -> u32 {
    last_member_row + DASHBOARD_CHART_ANCHOR_ROW_OFFSET
}

// --- Member columns A–I -----------------------------------------------------

pub const DASHBOARD_MEMBER_COL_MEMBER: &str = "A";
pub const DASHBOARD_MEMBER_COL_MEMBER_INDEX: u32 = 1;
pub const DASHBOARD_MEMBER_COL_ROLE: &str = "B";
pub const DASHBOARD_MEMBER_COL_ROLE_INDEX: u32 = 2;
pub const DASHBOARD_MEMBER_COL_MAIN: &str = "C";
pub const DASHBOARD_MEMBER_COL_MAIN_INDEX: u32 = 3;
pub const DASHBOARD_MEMBER_COL_SUPPORT: &str = "D";
pub const DASHBOARD_MEMBER_COL_SUPPORT_INDEX: u32 = 4;
pub const DASHBOARD_MEMBER_COL_OT: &str = "E";
pub const DASHBOARD_MEMBER_COL_OT_INDEX: u32 = 5;
pub const DASHBOARD_MEMBER_COL_WAITING: &str = "F";
pub const DASHBOARD_MEMBER_COL_WAITING_INDEX: u32 = 6;
pub const DASHBOARD_MEMBER_COL_WORK: &str = "G";
pub const DASHBOARD_MEMBER_COL_WORK_INDEX: u32 = 7;
pub const DASHBOARD_MEMBER_COL_MD: &str = "H";
pub const DASHBOARD_MEMBER_COL_MD_INDEX: u32 = 8;
pub const DASHBOARD_MEMBER_COL_RATE: &str = "I";
pub const DASHBOARD_MEMBER_COL_RATE_INDEX: u32 = 9;
