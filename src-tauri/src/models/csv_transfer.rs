//! Models for CSV import/export of Settings data (mappings and holidays).

use serde::{Deserialize, Serialize};

/// Result of a successful CSV export (mapping or holidays).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CsvExportResult {
    pub path: String,
    pub file_name: String,
}

/// One problem discovered while importing a settings CSV file.
///
/// `line` is 1-based and counts the header line; `line == 0` denotes a
/// file-level error (for example invalid encoding or an unreadable file).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CsvRowError {
    pub line: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub column: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    pub reason: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn csv_export_result_serializes_camel_case_fields() {
        let result = CsvExportResult {
            path: "D:/exports/employee_mappings(1).csv".to_string(),
            file_name: "employee_mappings(1).csv".to_string(),
        };
        let value = serde_json::to_value(&result).unwrap();
        assert_eq!(
            value,
            json!({
                "path": "D:/exports/employee_mappings(1).csv",
                "fileName": "employee_mappings(1).csv",
            })
        );
        let parsed: CsvExportResult = serde_json::from_value(value).unwrap();
        assert_eq!(parsed, result);
    }

    #[test]
    fn csv_row_error_omits_absent_optional_fields() {
        let error = CsvRowError {
            line: 0,
            column: None,
            field: None,
            reason: "Tệp không phải UTF-8 hợp lệ.".to_string(),
        };
        let value = serde_json::to_value(&error).unwrap();
        assert_eq!(
            value,
            json!({
                "line": 0,
                "reason": "Tệp không phải UTF-8 hợp lệ.",
            })
        );
        let parsed: CsvRowError = serde_json::from_value(json!({
            "line": 0,
            "reason": "Tệp không phải UTF-8 hợp lệ.",
        }))
        .unwrap();
        assert_eq!(parsed, error);
    }

    #[test]
    fn csv_row_error_round_trips_with_column_and_field() {
        let error = CsvRowError {
            line: 3,
            column: Some("short_name".to_string()),
            field: Some("shortName".to_string()),
            reason: "short_name bị trùng với dòng 2 (không phân biệt hoa thường).".to_string(),
        };
        let value = serde_json::to_value(&error).unwrap();
        assert_eq!(
            value,
            json!({
                "line": 3,
                "column": "short_name",
                "field": "shortName",
                "reason": "short_name bị trùng với dòng 2 (không phân biệt hoa thường).",
            })
        );
        let parsed: CsvRowError = serde_json::from_value(value).unwrap();
        assert_eq!(parsed, error);
    }
}
