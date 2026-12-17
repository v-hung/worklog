//! Models describing imported timelog CSV files, warnings and parse results.

use crate::error::WarningCode;
use crate::models::timelog::TimelogRow;
use serde::{Deserialize, Serialize};

/// Load status of an imported CSV file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FileStatus {
    Ok,
    WithWarnings,
    Failed,
}

impl FileStatus {
    /// SCREAMING_SNAKE_CASE aliases matching the JSON/contract representation.
    pub const OK: Self = Self::Ok;
    pub const WITH_WARNINGS: Self = Self::WithWarnings;
    pub const FAILED: Self = Self::Failed;
}

/// Metadata for one CSV file loaded into the current session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FileEntry {
    pub id: String,
    pub file_name: String,
    pub path: String,
    pub loaded_order: u32,
    pub row_count: u32,
    pub valid_row_count: u32,
    pub warning_count: u32,
    pub status: FileStatus,
}

/// A warning emitted while parsing a file or exporting a report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RowWarning {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_id: Option<String>,
    pub file_name: String,
    pub line: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    pub code: WarningCode,
    pub message: String,
}

/// Internal parse result for one CSV file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ParsedFile {
    pub entry: FileEntry,
    pub rows: Vec<TimelogRow>,
    pub warnings: Vec<RowWarning>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::timelog::{IssueCategory, TimelogRow};
    use chrono::NaiveDate;
    use serde_json::json;

    #[test]
    fn file_status_serializes_screaming_snake_case_and_round_trips() {
        let cases = [
            (FileStatus::Ok, "OK"),
            (FileStatus::WithWarnings, "WITH_WARNINGS"),
            (FileStatus::Failed, "FAILED"),
        ];
        for (status, expected) in cases {
            let serialized = serde_json::to_string(&status).unwrap();
            assert_eq!(serialized, format!("\"{expected}\""));
            let parsed: FileStatus = serde_json::from_str(&serialized).unwrap();
            assert_eq!(parsed, status);
        }
        assert_eq!(FileStatus::OK, FileStatus::Ok);
        assert_eq!(FileStatus::WITH_WARNINGS, FileStatus::WithWarnings);
        assert_eq!(FileStatus::FAILED, FileStatus::Failed);
        assert!(serde_json::from_str::<FileStatus>("\"UNKNOWN\"").is_err());
    }

    #[test]
    fn file_entry_round_trips_with_contract_field_names() {
        let entry = FileEntry {
            id: "6a1f4a4f-3d2f-4d0f-9a57-7e2f5c8c9d10".to_string(),
            file_name: "timelog_multi_users.csv".to_string(),
            path: "/tmp/timelog_multi_users.csv".to_string(),
            loaded_order: 1,
            row_count: 10,
            valid_row_count: 8,
            warning_count: 2,
            status: FileStatus::WithWarnings,
        };

        let value = serde_json::to_value(&entry).unwrap();
        assert_eq!(value["id"], json!(entry.id));
        assert_eq!(value["fileName"], json!("timelog_multi_users.csv"));
        assert_eq!(value["path"], json!("/tmp/timelog_multi_users.csv"));
        assert_eq!(value["loadedOrder"], json!(1));
        assert_eq!(value["rowCount"], json!(10));
        assert_eq!(value["validRowCount"], json!(8));
        assert_eq!(value["warningCount"], json!(2));
        assert_eq!(value["status"], json!("WITH_WARNINGS"));

        let parsed: FileEntry = serde_json::from_value(value).unwrap();
        assert_eq!(parsed, entry);
    }

    #[test]
    fn row_warning_round_trips_and_omits_empty_optional_fields() {
        let warning = RowWarning {
            file_id: None,
            file_name: "broken.csv".to_string(),
            line: 0,
            field: None,
            code: WarningCode::CSV_READ_ERROR,
            message: "Không thể đọc nội dung tệp CSV.".to_string(),
        };

        let value = serde_json::to_value(&warning).unwrap();
        assert!(value.get("fileId").is_none());
        assert!(value.get("field").is_none());
        assert_eq!(value["fileName"], json!("broken.csv"));
        assert_eq!(value["line"], json!(0));
        assert_eq!(value["code"], json!("CSV_READ_ERROR"));
        assert_eq!(value["message"], json!("Không thể đọc nội dung tệp CSV."));
        let parsed: RowWarning = serde_json::from_value(value).unwrap();
        assert_eq!(parsed, warning);

        let warning_with_context = RowWarning {
            file_id: Some("file-1".to_string()),
            file_name: "timelog.csv".to_string(),
            line: 5,
            field: Some("Hours".to_string()),
            code: WarningCode::CSV_INVALID_HOURS,
            message: "Giá trị giờ trong dòng không hợp lệ.".to_string(),
        };
        let value = serde_json::to_value(&warning_with_context).unwrap();
        assert_eq!(value["fileId"], json!("file-1"));
        assert_eq!(value["field"], json!("Hours"));
        assert_eq!(value["code"], json!("CSV_INVALID_HOURS"));
        let parsed: RowWarning = serde_json::from_value(value).unwrap();
        assert_eq!(parsed, warning_with_context);
    }

    #[test]
    fn parsed_file_round_trips_with_rows_and_warnings() {
        let row = TimelogRow {
            source_file_id: "file-1".to_string(),
            source_file_name: "timelog.csv".to_string(),
            source_line: 2,
            date: NaiveDate::from_ymd_opt(2026, 12, 17).unwrap(),
            user: "Nguyễn Văn A".to_string(),
            issue_raw: "Task #3764: 主業務".to_string(),
            category: IssueCategory::MainWork,
            comment: String::new(),
            hours: 8.0,
        };
        let warning = RowWarning {
            file_id: Some("file-1".to_string()),
            file_name: "timelog.csv".to_string(),
            line: 3,
            field: Some("Date".to_string()),
            code: WarningCode::CSV_INVALID_DATE,
            message: "Giá trị ngày trong dòng không hợp lệ.".to_string(),
        };
        let parsed_file = ParsedFile {
            entry: FileEntry {
                id: "file-1".to_string(),
                file_name: "timelog.csv".to_string(),
                path: "/tmp/timelog.csv".to_string(),
                loaded_order: 0,
                row_count: 2,
                valid_row_count: 1,
                warning_count: 1,
                status: FileStatus::WithWarnings,
            },
            rows: vec![row],
            warnings: vec![warning],
        };

        let serialized = serde_json::to_string(&parsed_file).unwrap();
        let parsed: ParsedFile = serde_json::from_str(&serialized).unwrap();
        assert_eq!(parsed, parsed_file);
    }
}
