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
