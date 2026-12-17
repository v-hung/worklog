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

/// Column holding the team-level warning headcount (`I6`).
pub const DASHBOARD_TEAM_ALERT_COL: &str = "I";
pub const DASHBOARD_TEAM_ALERT_COL_INDEX: u32 = 9;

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dashboard_rows_and_columns_match_contract() {
        assert_eq!(DASHBOARD_TEAM_HEADER_ROW, 5);
        assert_eq!(DASHBOARD_TEAM_SUMMARY_ROW, 6);
        assert_eq!(DASHBOARD_MEMBER_HEADER_ROW, 9);
        assert_eq!(DASHBOARD_FIRST_MEMBER_ROW, 10);
        assert_eq!(DASHBOARD_TEMPLATE_MEMBER_STYLE_ROW, 10);

        let expected = [
            (DASHBOARD_MEMBER_COL_MEMBER, "A", 1),
            (DASHBOARD_MEMBER_COL_ROLE, "B", 2),
            (DASHBOARD_MEMBER_COL_MAIN, "C", 3),
            (DASHBOARD_MEMBER_COL_SUPPORT, "D", 4),
            (DASHBOARD_MEMBER_COL_OT, "E", 5),
            (DASHBOARD_MEMBER_COL_WAITING, "F", 6),
            (DASHBOARD_MEMBER_COL_WORK, "G", 7),
            (DASHBOARD_MEMBER_COL_MD, "H", 8),
            (DASHBOARD_MEMBER_COL_RATE, "I", 9),
        ];
        let actual = [
            (DASHBOARD_MEMBER_COL_MEMBER, DASHBOARD_MEMBER_COL_MEMBER_INDEX),
            (DASHBOARD_MEMBER_COL_ROLE, DASHBOARD_MEMBER_COL_ROLE_INDEX),
            (DASHBOARD_MEMBER_COL_MAIN, DASHBOARD_MEMBER_COL_MAIN_INDEX),
            (DASHBOARD_MEMBER_COL_SUPPORT, DASHBOARD_MEMBER_COL_SUPPORT_INDEX),
            (DASHBOARD_MEMBER_COL_OT, DASHBOARD_MEMBER_COL_OT_INDEX),
            (DASHBOARD_MEMBER_COL_WAITING, DASHBOARD_MEMBER_COL_WAITING_INDEX),
            (DASHBOARD_MEMBER_COL_WORK, DASHBOARD_MEMBER_COL_WORK_INDEX),
            (DASHBOARD_MEMBER_COL_MD, DASHBOARD_MEMBER_COL_MD_INDEX),
            (DASHBOARD_MEMBER_COL_RATE, DASHBOARD_MEMBER_COL_RATE_INDEX),
        ];
        let expected_pairs = expected.map(|(column, _, index)| (column, index));
        assert_eq!(actual, expected_pairs);

        for (column, letter, index) in expected {
            assert_eq!(column, letter);
            assert_eq!(index, u32::from(letter.as_bytes()[0] - b'A' + 1));
        }
    }

    #[test]
    fn dashboard_dynamic_rows_and_chart_constants_match_contract() {
        assert_eq!(DASHBOARD_MEMBER_LAST_ROW, "9 + N");
        assert_eq!(dashboard_member_last_row(0), 9);
        assert_eq!(dashboard_member_last_row(1), 10);
        assert_eq!(dashboard_member_last_row(3), 12);
        assert_eq!(dashboard_member_last_row(10), 19);

        assert_eq!(DASHBOARD_CHART_INITIAL_ANCHOR_CELL, "A12");
        assert_eq!(DASHBOARD_CHART_SERIES_NAME_CELL, "C9");
        assert_eq!(DASHBOARD_CHART_SERIES_COL, "C");
        assert_eq!(DASHBOARD_CHART_SERIES_COL_INDEX, 3);
        assert_eq!(DASHBOARD_CHART_CATEGORY_COL, "A");
        assert_eq!(DASHBOARD_CHART_CATEGORY_COL_INDEX, 1);
        assert_eq!(DASHBOARD_CHART_INITIAL_SERIES_RANGE, "C10:C10");
        assert_eq!(DASHBOARD_CHART_INITIAL_CATEGORY_RANGE, "A10:A10");
        assert_eq!(dashboard_chart_anchor_row(10), 12);
        assert_eq!(dashboard_chart_anchor_row(12), 14);
        assert_eq!(dashboard_chart_anchor_row(19), 21);
    }
}
