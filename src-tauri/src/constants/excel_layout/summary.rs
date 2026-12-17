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

/// Total-row label template with the employee count injected.
pub const SUMMARY_TOTAL_LABEL_TEMPLATE: &str =
    "チーム合計／平均 ｜ TỔNG CỘNG / TRUNG BÌNH ({n} NGƯỜI)";

/// Build the dynamic total-row label for `employee_count` employees.
pub fn summary_total_label(employee_count: u32) -> String {
    SUMMARY_TOTAL_LABEL_TEMPLATE.replace("{n}", &employee_count.to_string())
}

/// Columns summed on the Summary total row (`D`..`J`).
pub const SUMMARY_TOTAL_SUM_COLUMNS: [&str; 7] = [
    SUMMARY_COL_STD_HOURS,
    SUMMARY_COL_MAIN,
    SUMMARY_COL_SUPPORT,
    SUMMARY_COL_OT,
    SUMMARY_COL_WAITING,
    SUMMARY_COL_WORK,
    SUMMARY_COL_MD,
];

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_cells_and_merges_match_contract() {
        assert_eq!(SUMMARY_PERIOD_VALUE_CELL, "H4");
        assert_eq!(SUMMARY_TEAM_SIZE_CELL, "L4");
        assert_eq!(SUMMARY_DAILY_BASE_CELL, "C5");
        assert_eq!(SUMMARY_STANDARD_DAYS_CELL, "H5");
        assert_eq!(SUMMARY_WARNING_THRESHOLD_CELL, "M5");
        assert_eq!(SUMMARY_FIRST_EMPLOYEE_ROW, 9);
        assert_eq!(SUMMARY_TEMPLATE_EMPLOYEE_ROW, 9);
        assert_eq!(SUMMARY_TEMPLATE_TOTAL_ROW, 10);
        assert_eq!(SUMMARY_HEADER_ROW, 8);

        assert_eq!(SUMMARY_TITLE_MERGE, "A1:M1");
        assert_eq!(SUMMARY_SUBTITLE_MERGE, "A2:M2");
        assert_eq!(SUMMARY_PERIOD_VALUE_MERGE, "H4:I4");
        assert_eq!(SUMMARY_TEAM_SIZE_MERGE, "L4:M4");
        assert_eq!(SUMMARY_SECTION_MERGE, "A7:M7");
    }

    #[test]
    fn summary_columns_match_contract() {
        let expected = [
            (SUMMARY_COL_NO, "A", 1),
            (SUMMARY_COL_MEMBER, "B", 2),
            (SUMMARY_COL_ROLE, "C", 3),
            (SUMMARY_COL_STD_HOURS, "D", 4),
            (SUMMARY_COL_MAIN, "E", 5),
            (SUMMARY_COL_SUPPORT, "F", 6),
            (SUMMARY_COL_OT, "G", 7),
            (SUMMARY_COL_WAITING, "H", 8),
            (SUMMARY_COL_WORK, "I", 9),
            (SUMMARY_COL_MD, "J", 10),
            (SUMMARY_COL_RATE, "K", 11),
            (SUMMARY_COL_CAUSE, "L", 12),
            (SUMMARY_COL_STATUS, "M", 13),
        ];
        let actual = [
            (SUMMARY_COL_NO, SUMMARY_COL_NO_INDEX),
            (SUMMARY_COL_MEMBER, SUMMARY_COL_MEMBER_INDEX),
            (SUMMARY_COL_ROLE, SUMMARY_COL_ROLE_INDEX),
            (SUMMARY_COL_STD_HOURS, SUMMARY_COL_STD_HOURS_INDEX),
            (SUMMARY_COL_MAIN, SUMMARY_COL_MAIN_INDEX),
            (SUMMARY_COL_SUPPORT, SUMMARY_COL_SUPPORT_INDEX),
            (SUMMARY_COL_OT, SUMMARY_COL_OT_INDEX),
            (SUMMARY_COL_WAITING, SUMMARY_COL_WAITING_INDEX),
            (SUMMARY_COL_WORK, SUMMARY_COL_WORK_INDEX),
            (SUMMARY_COL_MD, SUMMARY_COL_MD_INDEX),
            (SUMMARY_COL_RATE, SUMMARY_COL_RATE_INDEX),
            (SUMMARY_COL_CAUSE, SUMMARY_COL_CAUSE_INDEX),
            (SUMMARY_COL_STATUS, SUMMARY_COL_STATUS_INDEX),
        ];
        let expected_pairs = expected.map(|(column, _, index)| (column, index));
        assert_eq!(actual, expected_pairs);

        for (column, letter, index) in expected {
            assert_eq!(column, letter);
            assert_eq!(index, u32::from(letter.as_bytes()[0] - b'A' + 1));
            assert_eq!(column.chars().count(), 1);
        }
    }

    #[test]
    fn summary_total_row_is_dynamic() {
        assert_eq!(summary_total_row(0), 9);
        assert_eq!(summary_total_row(1), 10);
        assert_eq!(summary_total_row(3), 12);
        assert_eq!(summary_total_row(10), 19);
        assert_eq!(SUMMARY_TOTAL_LABEL_CELL, "A{t}");
        assert_eq!(SUMMARY_TOTAL_LABEL_RANGE, "A{t}:C{t}");
    }

    #[test]
    fn summary_headers_match_contract() {
        assert_eq!(SUMMARY_HEADER_NO, "No.");
        assert_eq!(SUMMARY_HEADER_MEMBER, "メンバー");
        assert_eq!(SUMMARY_HEADER_ROLE, "役割");
        assert_eq!(SUMMARY_HEADER_RATE, "実質稼働率");
        assert_eq!(SUMMARY_HEADER_STATUS, "判定");
    }
}
