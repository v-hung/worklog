//! Cell, row, column, merge and header constants for sheet `実績稼働時間`.
//!
//! Values mirror `contracts/excel-template-contract.md` sections 2.1–2.2.
//! Row constants are 1-based row numbers; column constants are letters with
//! separate `*_INDEX` constants holding 1-based column numbers.

// --- Static cells and merge ranges -----------------------------------------

pub const SUMMARY_TITLE_CELL: &str = "A1";
pub const SUMMARY_TITLE_MERGE: &str = "A1:M1";
pub const SUMMARY_SUBTITLE_CELL: &str = "A2";
pub const SUMMARY_SUBTITLE_MERGE: &str = "A2:M2";

pub const SUMMARY_PROJECT_LABEL_MERGE: &str = "A4:B4";
pub const SUMMARY_PROJECT_VALUE_MERGE: &str = "C4:E4";
pub const SUMMARY_PERIOD_LABEL_MERGE: &str = "F4:G4";
pub const SUMMARY_PERIOD_VALUE_CELL: &str = "H4";
pub const SUMMARY_PERIOD_VALUE_MERGE: &str = "H4:I4";
pub const SUMMARY_TEAM_SIZE_LABEL_MERGE: &str = "J4:K4";
pub const SUMMARY_TEAM_SIZE_CELL: &str = "L4";
pub const SUMMARY_TEAM_SIZE_MERGE: &str = "L4:M4";

pub const SUMMARY_DAILY_BASE_LABEL_MERGE: &str = "A5:B5";
pub const SUMMARY_DAILY_BASE_CELL: &str = "C5";
pub const SUMMARY_DAILY_BASE_UNIT_CELL: &str = "D5";
pub const SUMMARY_STANDARD_DAYS_LABEL_MERGE: &str = "F5:G5";
pub const SUMMARY_STANDARD_DAYS_CELL: &str = "H5";
pub const SUMMARY_STANDARD_DAYS_UNIT_CELL: &str = "I5";
pub const SUMMARY_WARNING_THRESHOLD_LABEL_MERGE: &str = "J5:L5";
pub const SUMMARY_WARNING_THRESHOLD_CELL: &str = "M5";

pub const SUMMARY_SECTION_CELL: &str = "A7";
pub const SUMMARY_SECTION_MERGE: &str = "A7:M7";

// --- Rows -------------------------------------------------------------------

/// Header row (`A8:M8`).
pub const SUMMARY_HEADER_ROW: u32 = 8;
/// First employee data row; always starts at row 9.
pub const SUMMARY_FIRST_EMPLOYEE_ROW: u32 = 9;
/// Template employee style row.
pub const SUMMARY_TEMPLATE_EMPLOYEE_ROW: u32 = 9;
/// Template total style row (not used as a fixed output row).
pub const SUMMARY_TEMPLATE_TOTAL_ROW: u32 = 10;
/// Total row style/data offset from the first employee row: `t = 9 + N`.
pub const SUMMARY_TOTAL_ROW_OFFSET: u32 = SUMMARY_FIRST_EMPLOYEE_ROW;

/// Dynamic total label range (`A{t}:C{t}`, template sample `A10:C10`).
pub const SUMMARY_TOTAL_LABEL_RANGE: &str = "A{t}:C{t}";
/// Dynamic total label cell (`A{t}`).
pub const SUMMARY_TOTAL_LABEL_CELL: &str = "A{t}";
/// Contract placeholder for the employee count `N`.
pub const SUMMARY_EMPLOYEE_ROW_COUNT: &str = "N";

/// Compute the dynamic total row `t = 9 + N` for `employee_count` employees.
pub const fn summary_total_row(employee_count: u32) -> u32 {
    SUMMARY_FIRST_EMPLOYEE_ROW + employee_count
}

// --- Columns A–M ------------------------------------------------------------

pub const SUMMARY_COL_NO: &str = "A";
pub const SUMMARY_COL_NO_INDEX: u32 = 1;
pub const SUMMARY_COL_MEMBER: &str = "B";
pub const SUMMARY_COL_MEMBER_INDEX: u32 = 2;
pub const SUMMARY_COL_ROLE: &str = "C";
pub const SUMMARY_COL_ROLE_INDEX: u32 = 3;
pub const SUMMARY_COL_STD_HOURS: &str = "D";
pub const SUMMARY_COL_STD_HOURS_INDEX: u32 = 4;
pub const SUMMARY_COL_MAIN: &str = "E";
pub const SUMMARY_COL_MAIN_INDEX: u32 = 5;
pub const SUMMARY_COL_SUPPORT: &str = "F";
pub const SUMMARY_COL_SUPPORT_INDEX: u32 = 6;
pub const SUMMARY_COL_OT: &str = "G";
pub const SUMMARY_COL_OT_INDEX: u32 = 7;
pub const SUMMARY_COL_WAITING: &str = "H";
pub const SUMMARY_COL_WAITING_INDEX: u32 = 8;
pub const SUMMARY_COL_WORK: &str = "I";
pub const SUMMARY_COL_WORK_INDEX: u32 = 9;
pub const SUMMARY_COL_MD: &str = "J";
pub const SUMMARY_COL_MD_INDEX: u32 = 10;
pub const SUMMARY_COL_RATE: &str = "K";
pub const SUMMARY_COL_RATE_INDEX: u32 = 11;
pub const SUMMARY_COL_CAUSE: &str = "L";
pub const SUMMARY_COL_CAUSE_INDEX: u32 = 12;
pub const SUMMARY_COL_STATUS: &str = "M";
pub const SUMMARY_COL_STATUS_INDEX: u32 = 13;

// --- Header texts (contract table 2.2) --------------------------------------

pub const SUMMARY_HEADER_NO: &str = "No.";
pub const SUMMARY_HEADER_MEMBER: &str = "メンバー";
pub const SUMMARY_HEADER_ROLE: &str = "役割";
pub const SUMMARY_HEADER_STD_HOURS: &str = "所定時間 (h)";
pub const SUMMARY_HEADER_MAIN: &str = "主業務時間 (h)";
pub const SUMMARY_HEADER_SUPPORT: &str = "兼務・支援・会議 (h)";
pub const SUMMARY_HEADER_OT: &str = "OT時間 (h)";
pub const SUMMARY_HEADER_WAITING: &str = "待機・手待ち (h)";
pub const SUMMARY_HEADER_WORK: &str = "実質稼働時間 (h)";
pub const SUMMARY_HEADER_MD: &str = "実質稼働日数 (MD)";
pub const SUMMARY_HEADER_RATE: &str = "実質稼働率";
pub const SUMMARY_HEADER_CAUSE: &str = "待機・遅延・負荷の主な要因";
pub const SUMMARY_HEADER_STATUS: &str = "判定";
