//! CSV timelog parser.
//!
//! Handles UTF-8 (with or without BOM), Japanese text, quoted fields with
//! embedded commas/newlines, header matching by column name, date/hours
//! validation and issue category classification.

use std::path::Path;

use chrono::NaiveDate;
use csv::ReaderBuilder;
use encoding_rs::UTF_8;

use crate::constants::categories::lookup_category;
use crate::constants::csv_schema::{
    CSV_COL_COMMENT, CSV_COL_DATE, CSV_COL_HOURS, CSV_COL_ISSUE, CSV_COL_USER,
    CSV_REQUIRED_COLUMNS,
};
use crate::error::WarningCode;
use crate::models::file::{FileEntry, FileStatus, ParsedFile, RowWarning};
use crate::models::timelog::{IssueCategory, TimelogRow};

fn failed_file(
    file_id: &str,
    file_name: &str,
    path: &str,
    loaded_order: u32,
    code: WarningCode,
    message: String,
) -> ParsedFile {
    let warning = RowWarning {
        file_id: Some(file_id.to_string()),
        file_name: file_name.to_string(),
        line: 0,
        field: None,
        code,
        message,
    };
    ParsedFile {
        entry: FileEntry {
            id: file_id.to_string(),
            file_name: file_name.to_string(),
            path: path.to_string(),
            loaded_order,
            row_count: 0,
            valid_row_count: 0,
            warning_count: 1,
            status: FileStatus::Failed,
        },
        rows: Vec::new(),
        warnings: vec![warning],
    }
}

enum IssueClassifyError {
    MissingTaskCode,
    UnknownCategory,
}

fn classify_issue(raw: &str) -> Result<IssueCategory, IssueClassifyError> {
    let Some(hash_index) = raw.find('#') else {
        return Err(IssueClassifyError::MissingTaskCode);
    };

    let after_hash = &raw[hash_index + 1..];
    let digit_count = after_hash
        .chars()
        .take_while(|character| character.is_ascii_digit())
        .count();
    if digit_count == 0 {
        return Err(IssueClassifyError::MissingTaskCode);
    }

    let remainder = after_hash[digit_count..].trim_start();
    let remainder = remainder
        .strip_prefix(':')
        .or_else(|| remainder.strip_prefix('：'))
        .unwrap_or(remainder);
    let label = remainder.trim();

    match lookup_category(label) {
        Some(category) => Ok(category),
        None => Err(IssueClassifyError::UnknownCategory),
    }
}

fn parse_date(raw: &str) -> Option<NaiveDate> {
    let value = raw.trim();
    if value.is_empty() {
        return None;
    }
    for format in ["%m/%d/%Y", "%Y/%m/%d", "%Y-%m-%d"] {
        if let Ok(date) = NaiveDate::parse_from_str(value, format) {
            return Some(date);
        }
    }
    None
}

fn parse_hours(raw: &str) -> Option<f64> {
    let value = raw.trim();
    if value.is_empty() {
        return None;
    }
    let hours = value.parse::<f64>().ok()?;
    if !hours.is_finite() || hours < 0.0 {
        return None;
    }
    Some(hours)
}

/// Parse CSV content already loaded into memory.
///
/// `loaded_order` is stored on the produced `FileEntry`. The caller provides
/// the file identifiers so unit tests can exercise parsing without disk IO.
pub fn parse_csv_bytes(
    content: &[u8],
    file_id: &str,
    file_name: &str,
    path: &str,
    loaded_order: u32,
) -> ParsedFile {
    let content = content.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(content);
    let (decoded, had_errors) = UTF_8.decode_without_bom_handling(content);
    if had_errors {
        return failed_file(
            file_id,
            file_name,
            path,
            loaded_order,
            WarningCode::CsvInvalidEncoding,
            format!("Tệp {file_name} không phải mã hóa UTF-8 hợp lệ."),
        );
    }

    let mut reader = ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .from_reader(decoded.as_bytes());

    let mut records = reader.records();
    let header_record = match records.next() {
        Some(Ok(record)) => record,
        Some(Err(err)) => {
            return failed_file(
                file_id,
                file_name,
                path,
                loaded_order,
                WarningCode::CsvReadError,
                format!("Không thể đọc phần tiêu đề của tệp {file_name}: {err}"),
            );
        }
        None => {
            return failed_file(
                file_id,
                file_name,
                path,
                loaded_order,
                WarningCode::CsvMissingColumns,
                format!(
                    "Tệp {file_name} thiếu các cột bắt buộc: {}.",
                    CSV_REQUIRED_COLUMNS.join(", ")
                ),
            );
        }
    };

    let mut column_index: [Option<usize>; 5] = [None; 5];
    for (index, field) in header_record.iter().enumerate() {
        let name = field.trim().trim_start_matches('\u{feff}').trim();
        match name {
            CSV_COL_DATE => column_index[0].get_or_insert(index),
            CSV_COL_USER => column_index[1].get_or_insert(index),
            CSV_COL_ISSUE => column_index[2].get_or_insert(index),
            CSV_COL_COMMENT => column_index[3].get_or_insert(index),
            CSV_COL_HOURS => column_index[4].get_or_insert(index),
            _ => continue,
        };
    }

    let missing: Vec<&str> = CSV_REQUIRED_COLUMNS
        .iter()
        .zip(column_index.iter())
        .filter_map(|(name, index)| index.is_none().then_some(*name))
        .collect();
    if !missing.is_empty() {
        return failed_file(
            file_id,
            file_name,
            path,
            loaded_order,
            WarningCode::CsvMissingColumns,
            format!(
                "Tệp {file_name} thiếu các cột bắt buộc: {}.",
                missing.join(", ")
            ),
        );
    }

    let date_index = column_index[0].unwrap();
    let user_index = column_index[1].unwrap();
    let issue_index = column_index[2].unwrap();
    let comment_index = column_index[3].unwrap();
    let hours_index = column_index[4].unwrap();

    let mut rows: Vec<TimelogRow> = Vec::new();
    let mut warnings: Vec<RowWarning> = Vec::new();
    let mut row_count: u32 = 0;
    let mut record_number: u32 = 1;

    let push_warning = |warnings: &mut Vec<RowWarning>,
                        line: u32,
                        field: &str,
                        code: WarningCode,
                        message: String| {
        warnings.push(RowWarning {
            file_id: Some(file_id.to_string()),
            file_name: file_name.to_string(),
            line,
            field: Some(field.to_string()),
            code,
            message,
        });
    };

    for record_result in records {
        record_number += 1;
        let record = match record_result {
            Ok(record) => record,
            Err(err) => {
                warnings.push(RowWarning {
                    file_id: Some(file_id.to_string()),
                    file_name: file_name.to_string(),
                    line: record_number,
                    field: None,
                    code: WarningCode::CsvReadError,
                    message: format!("Không thể đọc dòng {record_number} của tệp {file_name}: {err}"),
                });
                continue;
            }
        };
        row_count += 1;

        let field = |index: usize| record.get(index).unwrap_or("");

        let date_raw = field(date_index);
        let Some(date) = parse_date(date_raw) else {
            push_warning(
                &mut warnings,
                record_number,
                CSV_COL_DATE,
                WarningCode::CsvInvalidDate,
                format!(
                    "Dòng {record_number} (tệp {file_name}): giá trị ngày '{}' không hợp lệ.",
                    date_raw.trim()
                ),
            );
            continue;
        };

        let user_raw = field(user_index);
        let user = user_raw.trim();
        if user.is_empty() {
            push_warning(
                &mut warnings,
                record_number,
                CSV_COL_USER,
                WarningCode::CsvEmptyUser,
                format!("Dòng {record_number} (tệp {file_name}): tên nhân sự bị trống."),
            );
            continue;
        }

        let issue_raw = field(issue_index).trim();
        let category = match classify_issue(issue_raw) {
            Ok(category) => category,
            Err(IssueClassifyError::MissingTaskCode) => {
                push_warning(
                    &mut warnings,
                    record_number,
                    CSV_COL_ISSUE,
                    WarningCode::CsvMissingTaskCode,
                    format!(
                        "Dòng {record_number} (tệp {file_name}): cột Issue '{}' thiếu mã task #xxxx.",
                        issue_raw
                    ),
                );
                continue;
            }
            Err(IssueClassifyError::UnknownCategory) => {
                push_warning(
                    &mut warnings,
                    record_number,
                    CSV_COL_ISSUE,
                    WarningCode::CsvUnknownIssueCategory,
                    format!(
                        "Dòng {record_number} (tệp {file_name}): loại công việc trong Issue '{}' không thuộc 4 loại quy định.",
                        issue_raw
                    ),
                );
                continue;
            }
        };

        let hours_raw = field(hours_index);
        let Some(hours) = parse_hours(hours_raw) else {
            push_warning(
                &mut warnings,
                record_number,
                CSV_COL_HOURS,
                WarningCode::CsvInvalidHours,
                format!(
                    "Dòng {record_number} (tệp {file_name}): giá trị giờ '{}' không hợp lệ.",
                    hours_raw.trim()
                ),
            );
            continue;
        };

        // Normalize CRLF/CR inside quoted multiline comments so comments keep
        // consistent `\n` line separators regardless of the CSV file's EOL.
        let comment = field(comment_index)
            .replace("\r\n", "\n")
            .replace('\r', "\n");
        let comment = comment.trim().to_string();

        rows.push(TimelogRow {
            source_file_id: file_id.to_string(),
            source_file_name: file_name.to_string(),
            source_line: record_number,
            date,
            user: user.to_string(),
            issue_raw: issue_raw.to_string(),
            category,
            comment,
            hours,
        });
    }

    let status = if rows.is_empty() && !warnings.is_empty() {
        FileStatus::Failed
    } else if !warnings.is_empty() {
        FileStatus::WithWarnings
    } else {
        FileStatus::Ok
    };

    ParsedFile {
        entry: FileEntry {
            id: file_id.to_string(),
            file_name: file_name.to_string(),
            path: path.to_string(),
            loaded_order,
            row_count,
            valid_row_count: rows.len() as u32,
            warning_count: warnings.len() as u32,
            status,
        },
        rows,
        warnings,
    }
}

/// Parse a CSV timelog file from disk.
///
/// IO/read errors are reported as a `FAILED` `ParsedFile` entry with a file
/// level `RowWarning` instead of panicking.
pub fn parse_csv_file(path: &Path, file_id: &str, loaded_order: u32) -> ParsedFile {
    let path_string = path.to_string_lossy().into_owned();
    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path_string.clone());

    match std::fs::read(path) {
        Ok(content) => parse_csv_bytes(&content, file_id, &file_name, &path_string, loaded_order),
        Err(err) => failed_file(
            file_id,
            &file_name,
            &path_string,
            loaded_order,
            WarningCode::CsvReadError,
            format!("Không thể đọc tệp CSV {file_name}: {err}"),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::WarningCode;
    use crate::models::file::{FileStatus, RowWarning};
    use crate::models::timelog::{IssueCategory, TimelogRow};
    use chrono::NaiveDate;

    fn parse(content: &str) -> ParsedFile {
        parse_csv_bytes(
            content.as_bytes(),
            "file-test",
            "timelog.csv",
            "C:/tmp/timelog.csv",
            0,
        )
    }

    fn assert_close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() <= 1e-9,
            "expected {expected}, got {actual}"
        );
    }

    fn assert_warning(
        warning: &RowWarning,
        expected_line: u32,
        expected_field: Option<&str>,
        expected_code: WarningCode,
    ) {
        assert_eq!(warning.file_id.as_deref(), Some("file-test"));
        assert_eq!(warning.file_name, "timelog.csv");
        assert_eq!(warning.line, expected_line);
        assert_eq!(warning.field.as_deref(), expected_field);
        assert_eq!(warning.code, expected_code);
        assert!(
            !warning.message.trim().is_empty(),
            "warning message must not be empty"
        );
    }

    #[test]
    fn parses_utf8_bom_japanese_and_crlf() {
        let content = "\u{feff}Date,User,Issue,Comment,Hours\r\n\
12/17/2026,Nguyễn Văn A,Task #3764: 主業務,開発対応,8\r\n";
        let parsed = parse(content);

        assert_eq!(parsed.entry.status, FileStatus::OK);
        assert_eq!(parsed.entry.row_count, 1);
        assert_eq!(parsed.entry.valid_row_count, 1);
        assert_eq!(parsed.entry.warning_count, 0);
        assert!(parsed.warnings.is_empty());
        assert_eq!(parsed.rows.len(), 1);

        let row = &parsed.rows[0];
        assert_eq!(row.source_file_id, "file-test");
        assert_eq!(row.source_file_name, "timelog.csv");
        assert_eq!(row.source_line, 2);
        assert_eq!(row.date, NaiveDate::from_ymd_opt(2026, 12, 17).unwrap());
        assert_eq!(row.user, "Nguyễn Văn A");
        assert_eq!(row.issue_raw, "Task #3764: 主業務");
        assert_eq!(row.category, IssueCategory::MainWork);
        assert_eq!(row.comment, "開発対応");
        assert_close(row.hours, 8.0);
    }

    #[test]
    fn parses_quoted_comma_newline_and_escaped_quotes() {
        let content = "Date,User,Issue,Comment,Hours\r\n\
12/17/2026,User A,Task #3764: 主業務,\"Họp daily, bàn kế hoạch\",2.5\r\n\
12/18/2026,User A,Task #3786: 残業,\"Dòng 1\nDòng \"\"2\"\"\",1.25\r\n";
        let parsed = parse(content);

        assert_eq!(parsed.entry.status, FileStatus::OK);
        assert_eq!(parsed.entry.row_count, 2);
        assert_eq!(parsed.rows.len(), 2);
        assert!(parsed.warnings.is_empty());

        assert_eq!(parsed.rows[0].source_line, 2);
        assert_eq!(parsed.rows[0].comment, "Họp daily, bàn kế hoạch");
        assert_close(parsed.rows[0].hours, 2.5);

        assert_eq!(parsed.rows[1].source_line, 3);
        assert_eq!(parsed.rows[1].comment, "Dòng 1\nDòng \"2\"");
        assert_eq!(parsed.rows[1].category, IssueCategory::Overtime);
        assert_close(parsed.rows[1].hours, 1.25);
    }

    #[test]
    fn matches_headers_by_name_independent_of_column_order_and_ignores_extra_columns() {
        let content = "Comment,Hours,Extra,User,Date,Issue\n\
Ghi chú,7.5,ignored,Trần Thị B,2026/12/18,Task #3785: 作業待ち\n";
        let parsed = parse(content);

        assert_eq!(parsed.entry.status, FileStatus::OK);
        assert_eq!(parsed.rows.len(), 1);
        let row = &parsed.rows[0];
        assert_eq!(row.date, NaiveDate::from_ymd_opt(2026, 12, 18).unwrap());
        assert_eq!(row.user, "Trần Thị B");
        assert_eq!(row.category, IssueCategory::Waiting);
        assert_eq!(row.comment, "Ghi chú");
        assert_close(row.hours, 7.5);
    }

    #[test]
    fn missing_required_column_marks_file_failed() {
        let content = "Date,User,Issue,Hours\n12/17/2026,User A,Task #3764: 主業務,8\n";
        let parsed = parse(content);

        assert_eq!(parsed.entry.status, FileStatus::FAILED);
        assert_eq!(parsed.entry.row_count, 0);
        assert_eq!(parsed.entry.valid_row_count, 0);
        assert_eq!(parsed.entry.warning_count, 1);
        assert!(parsed.rows.is_empty());
        assert_eq!(parsed.warnings.len(), 1);

        let warning = &parsed.warnings[0];
        assert_eq!(warning.file_id.as_deref(), Some("file-test"));
        assert_eq!(warning.file_name, "timelog.csv");
        assert_eq!(warning.line, 0);
        assert_eq!(warning.field, None);
        assert_eq!(warning.code, WarningCode::CSV_MISSING_COLUMNS);
        assert!(
            warning.message.contains("Comment"),
            "message should mention missing column: {}",
            warning.message
        );
    }

    #[test]
    fn classifies_categories_after_task_code_including_other_numbers() {
        let content = "Date,User,Issue,Comment,Hours\n\
12/17/2026,User A,Task #3764: 主業務,,1\n\
12/17/2026,User A,Task #3784: サポート作業,,1\n\
12/17/2026,User A,Task #3785: 作業待ち,,1\n\
12/17/2026,User A,Task #3786: 残業,,1\n\
12/17/2026,User A,#9999: 主業務,,1\n\
12/17/2026,User A,Task #42:   主業務  ,,1\n\
12/17/2026,User A,Task #43：残業,,1\n";
        let parsed = parse(content);

        assert_eq!(parsed.entry.status, FileStatus::OK);
        assert_eq!(parsed.rows.len(), 7);
        assert!(parsed.warnings.is_empty());

        let categories: Vec<IssueCategory> = parsed.rows.iter().map(|row| row.category).collect();
        assert_eq!(
            categories,
            vec![
                IssueCategory::MainWork,
                IssueCategory::Support,
                IssueCategory::Waiting,
                IssueCategory::Overtime,
                IssueCategory::MainWork,
                IssueCategory::MainWork,
                IssueCategory::Overtime,
            ]
        );
    }

    #[test]
    fn missing_task_code_and_unknown_category_emit_warnings_with_context() {
        let content = "Date,User,Issue,Comment,Hours\n\
12/17/2026,User A,主業務,Không có mã,2\n\
12/17/2026,User A,Task #1234: 会議,Loại lạ,2\n\
12/17/2026,User A,Task #3764: 主業務,Hợp lệ,3\n";
        let parsed = parse(content);

        assert_eq!(parsed.entry.status, FileStatus::WITH_WARNINGS);
        assert_eq!(parsed.entry.row_count, 3);
        assert_eq!(parsed.entry.valid_row_count, 1);
        assert_eq!(parsed.entry.warning_count, 2);
        assert_eq!(parsed.rows.len(), 1);
        assert_eq!(parsed.rows[0].source_line, 4);
        assert_eq!(parsed.warnings.len(), 2);

        assert_warning(
            &parsed.warnings[0],
            2,
            Some("Issue"),
            WarningCode::CSV_MISSING_TASK_CODE,
        );
        assert_warning(
            &parsed.warnings[1],
            3,
            Some("Issue"),
            WarningCode::CSV_UNKNOWN_ISSUE_CATEGORY,
        );
    }

    #[test]
    fn accepts_supported_date_formats_and_warns_on_invalid_dates() {
        let content = "Date,User,Issue,Comment,Hours\n\
12/17/2026,User A,Task #3764: 主業務,,1\n\
1/2/2026,User A,Task #3764: 主業務,,1\n\
2026/12/18,User A,Task #3764: 主業務,,1\n\
2026-12-19,User A,Task #3764: 主業務,,1\n\
13/40/2026,User A,Task #3764: 主業務,,1\n\
not-a-date,User A,Task #3764: 主業務,,1\n";
        let parsed = parse(content);

        assert_eq!(parsed.entry.row_count, 6);
        assert_eq!(parsed.entry.valid_row_count, 4);
        assert_eq!(parsed.rows.len(), 4);
        let dates: Vec<NaiveDate> = parsed.rows.iter().map(|row| row.date).collect();
        assert_eq!(
            dates,
            vec![
                NaiveDate::from_ymd_opt(2026, 12, 17).unwrap(),
                NaiveDate::from_ymd_opt(2026, 1, 2).unwrap(),
                NaiveDate::from_ymd_opt(2026, 12, 18).unwrap(),
                NaiveDate::from_ymd_opt(2026, 12, 19).unwrap(),
            ]
        );
        assert_eq!(parsed.warnings.len(), 2);
        assert_warning(
            &parsed.warnings[0],
            6,
            Some("Date"),
            WarningCode::CSV_INVALID_DATE,
        );
        assert_warning(
            &parsed.warnings[1],
            7,
            Some("Date"),
            WarningCode::CSV_INVALID_DATE,
        );
    }

    #[test]
    fn validates_hours_rejects_invalid_values_and_accepts_zero() {
        let content = "Date,User,Issue,Comment,Hours\n\
12/17/2026,User A,Task #3764: 主業務,Zero,0\n\
12/17/2026,User A,Task #3764: 主業務,Decimal,1.50\n\
12/17/2026,User A,Task #3764: 主業務,Empty,\n\
12/17/2026,User A,Task #3764: 主業務,Negative,-1\n\
12/17/2026,User A,Task #3764: 主業務,NaN,NaN\n\
12/17/2026,User A,Task #3764: 主業務,Infinity,Infinity\n\
12/17/2026,User A,Task #3764: 主業務,Text,abc\n";
        let parsed = parse(content);

        assert_eq!(parsed.entry.row_count, 7);
        assert_eq!(parsed.entry.valid_row_count, 2);
        assert_eq!(parsed.rows.len(), 2);
        assert_close(parsed.rows[0].hours, 0.0);
        assert_close(parsed.rows[1].hours, 1.5);

        assert_eq!(parsed.warnings.len(), 5);
        for (index, warning) in parsed.warnings.iter().enumerate() {
            assert_warning(
                warning,
                (index + 4) as u32,
                Some("Hours"),
                WarningCode::CSV_INVALID_HOURS,
            );
        }
    }

    #[test]
    fn empty_user_emits_warning_and_drops_row() {
        let content = "Date,User,Issue,Comment,Hours\n\
12/17/2026,   ,Task #3764: 主業務,Thiếu user,2\n\
12/17/2026,User A,Task #3764: 主業務,Hợp lệ,2\n";
        let parsed = parse(content);

        assert_eq!(parsed.entry.status, FileStatus::WITH_WARNINGS);
        assert_eq!(parsed.rows.len(), 1);
        assert_eq!(parsed.rows[0].source_line, 3);
        assert_eq!(parsed.warnings.len(), 1);
        assert_warning(
            &parsed.warnings[0],
            2,
            Some("User"),
            WarningCode::CSV_EMPTY_USER,
        );
    }

    #[test]
    fn does_not_deduplicate_identical_rows() {
        let content = "Date,User,Issue,Comment,Hours\n\
12/17/2026,User A,Task #3764: 主業務,Same,2.5\n\
12/17/2026,User A,Task #3764: 主業務,Same,2.5\n";
        let parsed = parse(content);

        assert_eq!(parsed.entry.row_count, 2);
        assert_eq!(parsed.entry.valid_row_count, 2);
        assert_eq!(parsed.entry.warning_count, 0);
        assert_eq!(parsed.rows.len(), 2);
        assert_eq!(parsed.rows[0].source_line, 2);
        assert_eq!(parsed.rows[1].source_line, 3);
        let first: &TimelogRow = &parsed.rows[0];
        let second: &TimelogRow = &parsed.rows[1];
        assert_eq!(first.user, second.user);
        assert_eq!(first.date, second.date);
        assert_eq!(first.category, second.category);
        assert_eq!(first.comment, second.comment);
        assert_eq!(first.hours, second.hours);
    }

    #[test]
    fn invalid_utf8_emits_encoding_warning() {
        let content = [0xFF, 0xFE, 0x00, 0x01];
        let parsed = parse_csv_bytes(
            &content,
            "file-test",
            "timelog.csv",
            "C:/tmp/timelog.csv",
            0,
        );

        assert_eq!(parsed.entry.status, FileStatus::FAILED);
        assert!(parsed.rows.is_empty());
        assert_eq!(parsed.warnings.len(), 1);
        assert_eq!(parsed.warnings[0].file_id.as_deref(), Some("file-test"));
        assert_eq!(parsed.warnings[0].file_name, "timelog.csv");
        assert_eq!(parsed.warnings[0].line, 0);
        assert_eq!(
            parsed.warnings[0].code,
            WarningCode::CSV_INVALID_ENCODING
        );
        assert!(!parsed.warnings[0].message.trim().is_empty());
    }
}
