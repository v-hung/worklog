//! Export template, output naming and default resource constants.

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
}
