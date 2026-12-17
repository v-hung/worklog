//! Constants for Settings CSV transfer (employee mappings and holidays).

/// Fixed header columns, in order, for employee mapping CSV files.
pub const MAPPING_CSV_HEADER: [&str; 3] = ["short_name", "full_name", "role"];

/// Fixed header columns, in order, for holiday CSV files.
pub const HOLIDAY_CSV_HEADER: [&str; 2] = ["date", "name"];

/// UTF-8 byte order mark required at the start of exported CSV files.
pub const CSV_ENCODING_BOM: &str = "\u{FEFF}";

/// Suggested file name when exporting employee mappings to CSV.
pub const MAPPING_CSV_EXPORT_FILE_NAME: &str = "employee_mappings.csv";

/// Suggested file name when exporting holidays to CSV.
pub const HOLIDAY_CSV_EXPORT_FILE_NAME: &str = "holidays.csv";

/// Logical field names used in `CsvRowError.field` for mapping rows.
pub const MAPPING_FIELD_SHORT_NAME: &str = "shortName";
pub const MAPPING_FIELD_FULL_NAME: &str = "fullName";
pub const MAPPING_FIELD_ROLE: &str = "role";

/// Logical field names used in `CsvRowError.field` for holiday rows.
pub const HOLIDAY_FIELD_DATE: &str = "date";
pub const HOLIDAY_FIELD_NAME: &str = "name";

/// Message template for a row error that identifies the CSV column.
pub const CSV_ROW_ERROR_FORMAT: &str = "Dòng {line}, cột {column}: {reason}";
/// Message template for a row error without a specific CSV column.
pub const CSV_ROW_ERROR_WITHOUT_COLUMN_FORMAT: &str = "Dòng {line}: {reason}";
/// Message template for a file-level error (`line == 0`).
pub const CSV_FILE_ERROR_FORMAT: &str = "Tệp: {reason}";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_headers_match_fixed_schema() {
        assert_eq!(MAPPING_CSV_HEADER, ["short_name", "full_name", "role"]);
        assert_eq!(HOLIDAY_CSV_HEADER, ["date", "name"]);
    }

    #[test]
    fn csv_bom_is_utf8_byte_order_mark() {
        assert_eq!(CSV_ENCODING_BOM, "\u{FEFF}");
        assert_eq!(CSV_ENCODING_BOM.as_bytes(), &[0xEF, 0xBB, 0xBF]);
    }

    #[test]
    fn suggested_csv_file_names_use_csv_extension() {
        for name in [MAPPING_CSV_EXPORT_FILE_NAME, HOLIDAY_CSV_EXPORT_FILE_NAME] {
            assert!(!name.trim().is_empty());
            assert!(name.ends_with(".csv"), "unexpected extension: {name}");
            assert!(!name.starts_with(CSV_ENCODING_BOM));
        }
        assert_ne!(MAPPING_CSV_EXPORT_FILE_NAME, HOLIDAY_CSV_EXPORT_FILE_NAME);
    }

    #[test]
    fn error_formats_define_line_and_column_placeholders() {
        assert_eq!(
            CSV_ROW_ERROR_FORMAT,
            "Dòng {line}, cột {column}: {reason}"
        );
        assert_eq!(
            CSV_ROW_ERROR_WITHOUT_COLUMN_FORMAT,
            "Dòng {line}: {reason}"
        );
        assert_eq!(CSV_FILE_ERROR_FORMAT, "Tệp: {reason}");

        let rendered = CSV_ROW_ERROR_FORMAT
            .replace("{line}", "3")
            .replace("{column}", "short_name")
            .replace("{reason}", "Tên viết tắt bị trùng.");
        assert_eq!(rendered, "Dòng 3, cột short_name: Tên viết tắt bị trùng.");
    }

    #[test]
    fn logical_field_names_match_binding_contract() {
        assert_eq!(MAPPING_FIELD_SHORT_NAME, "shortName");
        assert_eq!(MAPPING_FIELD_FULL_NAME, "fullName");
        assert_eq!(MAPPING_FIELD_ROLE, "role");
        assert_eq!(HOLIDAY_FIELD_DATE, "date");
        assert_eq!(HOLIDAY_FIELD_NAME, "name");
    }
}
