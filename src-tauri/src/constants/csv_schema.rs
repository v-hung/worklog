//! Required CSV column names.
//!
//! Values mirror `contracts/csv-input-contract.md` section 1.

pub const CSV_COL_DATE: &str = "Date";
pub const CSV_COL_USER: &str = "User";
pub const CSV_COL_ISSUE: &str = "Issue";
pub const CSV_COL_COMMENT: &str = "Comment";
pub const CSV_COL_HOURS: &str = "Hours";

/// All columns a timelog CSV file must contain.
pub const CSV_REQUIRED_COLUMNS: [&str; 5] = [
    CSV_COL_DATE,
    CSV_COL_USER,
    CSV_COL_ISSUE,
    CSV_COL_COMMENT,
    CSV_COL_HOURS,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_column_names_match_contract() {
        assert_eq!(CSV_COL_DATE, "Date");
        assert_eq!(CSV_COL_USER, "User");
        assert_eq!(CSV_COL_ISSUE, "Issue");
        assert_eq!(CSV_COL_COMMENT, "Comment");
        assert_eq!(CSV_COL_HOURS, "Hours");
        assert_eq!(
            CSV_REQUIRED_COLUMNS,
            [
                CSV_COL_DATE,
                CSV_COL_USER,
                CSV_COL_ISSUE,
                CSV_COL_COMMENT,
                CSV_COL_HOURS,
            ]
        );
    }
}
