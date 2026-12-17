//! Cell, row, column, merge and holiday-fill constants for sheet `TimeSheet_`.
//!
//! Values mirror `contracts/excel-template-contract.md` sections 3.1–3.2.
//! Row constants are 1-based row numbers; column constants are letters with
//! separate `*_INDEX` constants holding 1-based column numbers.

// --- Notes, section and header ---------------------------------------------

pub const TIMESHEET_NOTE_ROW_1: &str = "B1";
pub const TIMESHEET_NOTE_ROW_2: &str = "B2";
pub const TIMESHEET_SECTION_CELL: &str = "A4";
pub const TIMESHEET_SECTION_MERGE: &str = "A4:K4";
pub const TIMESHEET_HEADER_ROW: u32 = 5;
pub const TIMESHEET_COMMENT_HEADER_MERGE: &str = "J5:L5";

// --- Rows and template block ------------------------------------------------

/// First day row of the generated timesheet grid.
pub const TIMESHEET_FIRST_DAY_ROW: u32 = 6;
pub const TIMESHEET_TEMPLATE_WEEK_START_ROW: u32 = 6;
pub const TIMESHEET_TEMPLATE_WEEK_END_ROW: u32 = 10;
pub const TIMESHEET_TEMPLATE_TOTAL_ROW: u32 = 11;
pub const TIMESHEET_TEMPLATE_DAY_STYLE_ROW: u32 = 6;
pub const TIMESHEET_TEMPLATE_TOTAL_STYLE_ROW: u32 = 11;
/// Maximum working days (Monday–Friday) per week.
pub const TIMESHEET_MAX_DAYS_PER_WEEK: u32 = 5;

// --- Merge templates / dynamic ranges --------------------------------------

pub const TIMESHEET_MEMBER_MERGE_TEMPLATE: &str = "B6:B10";
/// Dynamic total label merge (`A{t}:C{t}`, template sample `A11:C11`).
pub const TIMESHEET_TOTAL_LABEL_MERGE: &str = "A{t}:C{t}";
/// Dynamic total label cell (`A{t}`).
pub const TIMESHEET_TOTAL_LABEL_CELL: &str = "A{t}";
/// Text written into the total label cell.
pub const TIMESHEET_TOTAL_LABEL: &str = "合計";
/// Dynamic total comment merge (`J{t}:L{t}`, template sample `J11:L11`).
pub const TIMESHEET_TOTAL_COMMENT_MERGE: &str = "J{t}:L{t}";
/// Dynamic per-day comment merge (`J{r}:L{r}`).
pub const TIMESHEET_DAY_COMMENT_MERGE: &str = "J{r}:L{r}";

// --- Holiday fill -----------------------------------------------------------

/// Columns filled with grey on holiday rows: A and C..M (indexes 1 and 3..=13).
pub const TIMESHEET_HOLIDAY_FILL_COLUMNS: [u32; 12] = [1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13];
/// Column B (index 2) is excluded from the holiday fill because it is merged per week.
pub const TIMESHEET_HOLIDAY_EXCLUDED_COL: u32 = 2;
pub const TIMESHEET_HOLIDAY_EXCLUDED_COL_LETTER: &str = "B";
/// ARGB grey solid fill for holiday rows.
pub const TIMESHEET_HOLIDAY_FILL_ARGB: &str = "FFD9D9D9";

/// Compute the dynamic total row `firstDayRow + totalDays`.
pub const fn timesheet_total_row(total_days: u32) -> u32 {
    TIMESHEET_FIRST_DAY_ROW + total_days
}

// --- Columns A–M ------------------------------------------------------------

pub const TIMESHEET_COL_NO: &str = "A";
pub const TIMESHEET_COL_NO_INDEX: u32 = 1;
pub const TIMESHEET_COL_MEMBER: &str = "B";
pub const TIMESHEET_COL_MEMBER_INDEX: u32 = 2;
pub const TIMESHEET_COL_PERIOD: &str = "C";
pub const TIMESHEET_COL_PERIOD_INDEX: u32 = 3;
pub const TIMESHEET_COL_MAIN: &str = "D";
pub const TIMESHEET_COL_MAIN_INDEX: u32 = 4;
pub const TIMESHEET_COL_SUPPORT: &str = "E";
pub const TIMESHEET_COL_SUPPORT_INDEX: u32 = 5;
/// Template order: F = overtime (`残業`).
pub const TIMESHEET_COL_OT: &str = "F";
pub const TIMESHEET_COL_OT_INDEX: u32 = 6;
/// Template order: G = waiting (`作業待ち`).
pub const TIMESHEET_COL_WAITING: &str = "G";
pub const TIMESHEET_COL_WAITING_INDEX: u32 = 7;
pub const TIMESHEET_COL_WORK: &str = "H";
pub const TIMESHEET_COL_WORK_INDEX: u32 = 8;
pub const TIMESHEET_COL_TOTAL_RECORDED: &str = "I";
pub const TIMESHEET_COL_TOTAL_RECORDED_INDEX: u32 = 9;
pub const TIMESHEET_COL_COMMENT_START: &str = "J";
pub const TIMESHEET_COL_COMMENT_START_INDEX: u32 = 10;
pub const TIMESHEET_COL_COMMENT_MID: &str = "K";
pub const TIMESHEET_COL_COMMENT_MID_INDEX: u32 = 11;
pub const TIMESHEET_COL_COMMENT_END: &str = "L";
pub const TIMESHEET_COL_COMMENT_END_INDEX: u32 = 12;
pub const TIMESHEET_COL_NOTE: &str = "M";
pub const TIMESHEET_COL_NOTE_INDEX: u32 = 13;

// --- Header texts (contract table 3.2) --------------------------------------

pub const TIMESHEET_HEADER_NO: &str = "No.";
pub const TIMESHEET_HEADER_MEMBER: &str = "メンバー";
pub const TIMESHEET_HEADER_PERIOD: &str = "期間／週／日";
pub const TIMESHEET_HEADER_MAIN: &str = "主業務時間 (h)";
pub const TIMESHEET_HEADER_SUPPORT: &str = "(h) Kiêm nhiệm/Hỗ trợ";
pub const TIMESHEET_HEADER_OT: &str = "OT時間 (h)";
pub const TIMESHEET_HEADER_WAITING: &str = "待ち (h) Rảnh / Chờ";
pub const TIMESHEET_HEADER_WORK: &str = "実質稼働 (h)";
pub const TIMESHEET_HEADER_TOTAL_RECORDED: &str = "合計記録 (h)";
pub const TIMESHEET_HEADER_COMMENT: &str = "内容 Nội dung task...";
pub const TIMESHEET_HEADER_NOTE: &str = "メモ・ブロッカー";
