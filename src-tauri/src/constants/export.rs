//! Export template, output naming and default resource constants.

use chrono::NaiveDate;

pub const TEMPLATE_FILE_NAME: &str = "実績稼働時間管理表_製造第二課.xlsx";
pub const OUTPUT_BASE_STEM: &str = "実績稼働時間管理表_製造第二課";
pub const OUTPUT_EXTENSION: &str = "xlsx";
/// Logical date pattern embedded in exported file names.
pub const OUTPUT_DATE_FORMAT: &str = "YYYYMMDD";
/// Chrono-compatible pattern equivalent to `OUTPUT_DATE_FORMAT`.
pub const OUTPUT_DATE_CHRONO_FORMAT: &str = "%Y%m%d";
/// Suffix template appended before the extension to avoid overwriting files.
pub const OUTPUT_SUFFIX_TEMPLATE: &str = "({n})";
/// Default template resource path bundled with the application.
pub const DEFAULT_TEMPLATE_RESOURCE: &str =
    "resources/templates/実績稼働時間管理表_製造第二課.xlsx";
/// Export error shown only when the session has no personnel at all.
pub const NO_EMPLOYEES_IN_SESSION_MESSAGE: &str =
    "Chưa có nhân sự nào trong phiên làm việc. Vui lòng nạp tệp timelog trước khi xuất.";

/// Build the exported workbook file name from the effective report period:
/// `<OUTPUT_BASE_STEM>-<YYYYMMDD start>-<YYYYMMDD end>.<OUTPUT_EXTENSION>`.
pub fn output_file_name(period_start: NaiveDate, period_end: NaiveDate) -> String {
    format!(
        "{}-{}-{}.{}",
        OUTPUT_BASE_STEM,
        period_start.format(OUTPUT_DATE_CHRONO_FORMAT),
        period_end.format(OUTPUT_DATE_CHRONO_FORMAT),
        OUTPUT_EXTENSION
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn export_constants_match_contract() {
        assert_eq!(TEMPLATE_FILE_NAME, "実績稼働時間管理表_製造第二課.xlsx");
        assert_eq!(OUTPUT_BASE_STEM, "実績稼働時間管理表_製造第二課");
        assert_eq!(OUTPUT_EXTENSION, "xlsx");
        assert_eq!(OUTPUT_DATE_FORMAT, "YYYYMMDD");
        assert_eq!(OUTPUT_DATE_CHRONO_FORMAT, "%Y%m%d");
        assert_eq!(OUTPUT_SUFFIX_TEMPLATE, "({n})");
        assert_eq!(
            DEFAULT_TEMPLATE_RESOURCE,
            "resources/templates/実績稼働時間管理表_製造第二課.xlsx"
        );
        assert!(TEMPLATE_FILE_NAME.starts_with(OUTPUT_BASE_STEM));
        assert!(TEMPLATE_FILE_NAME.ends_with(&format!(".{OUTPUT_EXTENSION}")));
        assert!(DEFAULT_TEMPLATE_RESOURCE.ends_with(TEMPLATE_FILE_NAME));
    }

    #[test]
    fn export_date_pattern_formats_compact_date() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 17).unwrap();
        assert_eq!(
            date.format(OUTPUT_DATE_CHRONO_FORMAT).to_string(),
            "20261217"
        );
    }

    #[test]
    fn output_file_name_uses_period_bounds() {
        let start = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
        let end = NaiveDate::from_ymd_opt(2026, 12, 18).unwrap();
        assert_eq!(
            output_file_name(start, end),
            "実績稼働時間管理表_製造第二課-20261214-20261218.xlsx"
        );

        let other_start = NaiveDate::from_ymd_opt(2026, 11, 2).unwrap();
        let other_end = NaiveDate::from_ymd_opt(2026, 12, 15).unwrap();
        assert_eq!(
            output_file_name(other_start, other_end),
            "実績稼働時間管理表_製造第二課-20261102-20261215.xlsx"
        );
        assert_ne!(output_file_name(start, end), output_file_name(other_start, other_end));
    }

    #[test]
    fn output_file_name_changes_with_start_and_end_dates() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
        let later = NaiveDate::from_ymd_opt(2027, 1, 5).unwrap();
        let base = output_file_name(date, date);
        assert_eq!(base, "実績稼働時間管理表_製造第二課-20261214-20261214.xlsx");
        assert_ne!(base, output_file_name(later, date));
        assert_ne!(base, output_file_name(date, later));
        assert!(base.starts_with(OUTPUT_BASE_STEM));
        assert!(base.ends_with(&format!(".{OUTPUT_EXTENSION}")));
    }

    #[test]
    fn output_file_name_supports_cross_year_and_leap_day_periods() {
        let start = NaiveDate::from_ymd_opt(2026, 12, 28).unwrap();
        let end = NaiveDate::from_ymd_opt(2027, 1, 8).unwrap();
        assert_eq!(
            output_file_name(start, end),
            "実績稼働時間管理表_製造第二課-20261228-20270108.xlsx"
        );

        let leap_day = NaiveDate::from_ymd_opt(2024, 2, 29).unwrap();
        assert_eq!(
            output_file_name(leap_day, leap_day),
            "実績稼働時間管理表_製造第二課-20240229-20240229.xlsx"
        );
    }

    #[test]
    fn output_file_name_uses_suffix_rule_for_duplicates_and_dotted_names() {
        use crate::services::output_naming::{candidate_file_name, split_file_name};

        let start = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
        let end = NaiveDate::from_ymd_opt(2026, 12, 18).unwrap();
        let base = output_file_name(start, end);
        let (stem, extension) = split_file_name(&base);
        assert_eq!(extension.as_deref(), Some(OUTPUT_EXTENSION));
        assert_eq!(candidate_file_name(&stem, extension.as_deref(), 0), base);
        assert_eq!(
            candidate_file_name(&stem, extension.as_deref(), 1),
            "実績稼働時間管理表_製造第二課-20261214-20261218(1).xlsx"
        );
        assert_eq!(
            candidate_file_name(&stem, extension.as_deref(), 2),
            "実績稼働時間管理表_製造第二課-20261214-20261218(2).xlsx"
        );

        // Suffixes go right before the final extension, preserving every
        // intermediate dot in a custom output name.
        let (dotted_stem, dotted_extension) =
            split_file_name("worklog.report.v1.20261214-20261218.xlsx");
        assert_eq!(
            candidate_file_name(&dotted_stem, dotted_extension.as_deref(), 1),
            "worklog.report.v1.20261214-20261218(1).xlsx"
        );
        assert_eq!(
            candidate_file_name(&dotted_stem, dotted_extension.as_deref(), 2),
            "worklog.report.v1.20261214-20261218(2).xlsx"
        );
    }
}
