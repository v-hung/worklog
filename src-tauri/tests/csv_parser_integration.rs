//! Integration tests for CSV parsing and aggregation using real fixtures.
//!
//! Expected values in this file are calculated independently by hand from the
//! fixture contents under `tests/fixtures/`.

use std::path::PathBuf;

use chrono::NaiveDate;
use worklog_lib::error::WarningCode;
use worklog_lib::models::file::{FileStatus, RowWarning};
use worklog_lib::models::timelog::{DailyUserSummary, IssueCategory};
use worklog_lib::services::aggregator::aggregate;
use worklog_lib::services::csv_parser::parse_csv_file;

fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

fn date(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).unwrap()
}

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 1e-9,
        "expected {expected}, got {actual}"
    );
}

fn assert_warning_shape(
    warning: &RowWarning,
    file_id: &str,
    file_name: &str,
    line: u32,
    field: Option<&str>,
    code: WarningCode,
) {
    assert_eq!(warning.file_id.as_deref(), Some(file_id));
    assert_eq!(warning.file_name, file_name);
    assert_eq!(warning.line, line);
    assert_eq!(warning.field.as_deref(), field);
    assert_eq!(warning.code, code);
    assert!(
        !warning.message.trim().is_empty(),
        "warning message must not be empty"
    );
}

fn find_summary<'a>(
    summaries: &'a [DailyUserSummary],
    user: &str,
    day: u32,
) -> &'a DailyUserSummary {
    summaries
        .iter()
        .find(|summary| summary.user == user && summary.date == date(2026, 12, day))
        .unwrap_or_else(|| panic!("missing summary for {user} on 2026-12-{day:02}"))
}

#[test]
fn parses_multi_user_fixture_and_aggregates_by_user_and_date() {
    let path = fixture_path("timelog_multi_users.csv");
    let parsed = parse_csv_file(&path, "file-multi", 0);

    assert_eq!(parsed.entry.id, "file-multi");
    assert_eq!(parsed.entry.file_name, "timelog_multi_users.csv");
    assert_eq!(parsed.entry.path, path.to_string_lossy());
    assert_eq!(parsed.entry.loaded_order, 0);
    assert_eq!(parsed.entry.row_count, 6);
    assert_eq!(parsed.entry.valid_row_count, 6);
    assert_eq!(parsed.entry.warning_count, 0);
    assert_eq!(parsed.entry.status, FileStatus::OK);
    assert!(parsed.warnings.is_empty());
    assert_eq!(parsed.rows.len(), 6);

    assert_eq!(parsed.rows[0].source_file_id, "file-multi");
    assert_eq!(parsed.rows[0].source_file_name, "timelog_multi_users.csv");
    assert_eq!(parsed.rows[0].source_line, 2);
    assert_eq!(parsed.rows[0].date, date(2026, 12, 17));
    assert_eq!(parsed.rows[0].user, "Trần Văn A");
    assert_eq!(parsed.rows[0].issue_raw, "Task #3764: 主業務");
    assert_eq!(parsed.rows[0].category, IssueCategory::MainWork);
    assert_eq!(parsed.rows[0].comment, "Phát triển API");
    assert_close(parsed.rows[0].hours, 6.5);

    assert_eq!(parsed.rows[1].category, IssueCategory::Support);
    assert_close(parsed.rows[1].hours, 1.5);
    assert_eq!(parsed.rows[2].category, IssueCategory::Waiting);
    assert_close(parsed.rows[2].hours, 2.0);
    assert_eq!(parsed.rows[3].category, IssueCategory::Overtime);
    assert_close(parsed.rows[3].hours, 2.5);
    assert_eq!(parsed.rows[4].category, IssueCategory::MainWork);
    assert_close(parsed.rows[4].hours, 7.25);
    assert_eq!(parsed.rows[5].source_line, 7);
    assert_close(parsed.rows[5].hours, 7.25);

    let summaries = aggregate(&[parsed]);
    assert_eq!(summaries.len(), 4);

    // Sorted by user (Unicode order: 'N' before 'T'), then by date.
    let b_17 = &summaries[0];
    assert_eq!(b_17.user, "Nguyễn Thị B");
    assert_eq!(b_17.date, date(2026, 12, 17));
    assert_close(b_17.main_work_hours, 0.0);
    assert_close(b_17.waiting_hours, 2.0);
    assert_close(b_17.total_hours, 2.0);
    assert_eq!(b_17.comments, vec!["Chờ môi trường staging"]);

    let b_18 = &summaries[1];
    assert_eq!(b_18.user, "Nguyễn Thị B");
    assert_eq!(b_18.date, date(2026, 12, 18));
    assert_close(b_18.main_work_hours, 14.5);
    assert_close(b_18.total_hours, 14.5);
    assert_eq!(
        b_18.comments,
        vec!["Phát triển báo cáo", "Phát triển báo cáo"]
    );

    let a_17 = &summaries[2];
    assert_eq!(a_17.user, "Trần Văn A");
    assert_eq!(a_17.date, date(2026, 12, 17));
    assert_close(a_17.main_work_hours, 6.5);
    assert_close(a_17.support_hours, 1.5);
    assert_close(a_17.waiting_hours, 0.0);
    assert_close(a_17.overtime_hours, 0.0);
    assert_close(a_17.total_hours, 8.0);
    assert_eq!(a_17.comments, vec!["Phát triển API", "Hỗ trợ review"]);

    let a_18 = &summaries[3];
    assert_eq!(a_18.user, "Trần Văn A");
    assert_eq!(a_18.date, date(2026, 12, 18));
    assert_close(a_18.main_work_hours, 0.0);
    assert_close(a_18.overtime_hours, 2.5);
    assert_close(a_18.total_hours, 2.5);
    assert_eq!(a_18.comments, vec!["Hotfix production"]);
}

#[test]
fn parses_quoted_multiline_and_reordered_header_fixture() {
    let path = fixture_path("timelog_quoted_multiline.csv");
    let parsed = parse_csv_file(&path, "file-quoted", 0);

    assert_eq!(parsed.entry.status, FileStatus::OK);
    assert_eq!(parsed.entry.row_count, 3);
    assert_eq!(parsed.entry.valid_row_count, 3);
    assert_eq!(parsed.entry.warning_count, 0);
    assert!(parsed.warnings.is_empty());
    assert_eq!(parsed.rows.len(), 3);

    assert_eq!(parsed.rows[0].source_line, 2);
    assert_eq!(parsed.rows[0].date, date(2026, 12, 17));
    assert_eq!(
        parsed.rows[0].comment,
        "Trao đổi với team, thống nhất kế hoạch"
    );
    assert_eq!(parsed.rows[0].category, IssueCategory::MainWork);
    assert_close(parsed.rows[0].hours, 3.0);

    // Logical CSV record number, not physical line number after a multiline cell.
    assert_eq!(parsed.rows[1].source_line, 3);
    assert_eq!(parsed.rows[1].date, date(2026, 12, 18));
    assert_eq!(parsed.rows[1].comment, "Dòng 1\nDòng \"2\"\nDòng 3");
    assert_eq!(parsed.rows[1].category, IssueCategory::Support);
    assert_close(parsed.rows[1].hours, 1.25);

    assert_eq!(parsed.rows[2].source_line, 4);
    assert_eq!(parsed.rows[2].date, date(2026, 12, 18));
    assert_eq!(parsed.rows[2].comment, "");
    assert_eq!(parsed.rows[2].category, IssueCategory::Waiting);
    assert_close(parsed.rows[2].hours, 0.5);

    let summaries = aggregate(&[parsed]);
    assert_eq!(summaries.len(), 2);

    let day_17 = find_summary(&summaries, "Trần Văn A", 17);
    assert_close(day_17.main_work_hours, 3.0);
    assert_close(day_17.total_hours, 3.0);
    assert_eq!(
        day_17.comments,
        vec!["Trao đổi với team, thống nhất kế hoạch"]
    );

    let day_18 = find_summary(&summaries, "Trần Văn A", 18);
    assert_close(day_18.support_hours, 1.25);
    assert_close(day_18.waiting_hours, 0.5);
    assert_close(day_18.total_hours, 1.75);
    assert_eq!(day_18.comments, vec!["Dòng 1\nDòng \"2\"\nDòng 3"]);
}

#[test]
fn parses_utf8_bom_japanese_fixture() {
    let path = fixture_path("timelog_bom_japanese.csv");
    let parsed = parse_csv_file(&path, "file-bom", 0);

    assert_eq!(parsed.entry.status, FileStatus::OK);
    assert_eq!(parsed.entry.row_count, 3);
    assert_eq!(parsed.entry.valid_row_count, 3);
    assert_eq!(parsed.entry.warning_count, 0);
    assert!(parsed.warnings.is_empty());
    assert_eq!(parsed.rows.len(), 3);

    assert_eq!(parsed.rows[0].source_line, 2);
    assert_eq!(parsed.rows[0].date, date(2026, 12, 17));
    assert_eq!(parsed.rows[0].user, "山田 太郎");
    assert_eq!(parsed.rows[0].issue_raw, "Task #3764: 主業務");
    assert_eq!(parsed.rows[0].category, IssueCategory::MainWork);
    assert_eq!(parsed.rows[0].comment, "機能開発");
    assert_close(parsed.rows[0].hours, 4.0);

    assert_eq!(parsed.rows[1].category, IssueCategory::Overtime);
    assert_eq!(parsed.rows[1].comment, "障害対応");
    assert_close(parsed.rows[1].hours, 1.5);

    assert_eq!(parsed.rows[2].user, "佐藤 花子");
    assert_eq!(parsed.rows[2].category, IssueCategory::Support);
    assert_eq!(parsed.rows[2].comment, "レビュー対応");
    assert_close(parsed.rows[2].hours, 3.25);

    let summaries = aggregate(&[parsed]);
    assert_eq!(summaries.len(), 2);

    // Sorted by user Unicode code point: 佐藤 (U+4F50) before 山田 (U+5C71).
    assert_eq!(summaries[0].user, "佐藤 花子");
    assert_eq!(summaries[0].date, date(2026, 12, 18));
    assert_close(summaries[0].support_hours, 3.25);
    assert_close(summaries[0].total_hours, 3.25);
    assert_eq!(summaries[0].comments, vec!["レビュー対応"]);

    let yamada_17 = find_summary(&summaries, "山田 太郎", 17);
    assert_close(yamada_17.main_work_hours, 4.0);
    assert_close(yamada_17.overtime_hours, 1.5);
    assert_close(yamada_17.total_hours, 5.5);
    assert_eq!(yamada_17.comments, vec!["機能開発", "障害対応"]);
}

#[test]
fn invalid_rows_fixture_emits_expected_warnings_and_keeps_valid_rows() {
    let path = fixture_path("timelog_invalid_rows.csv");
    let parsed = parse_csv_file(&path, "file-invalid", 0);

    assert_eq!(parsed.entry.row_count, 9);
    assert_eq!(parsed.entry.valid_row_count, 3);
    assert_eq!(parsed.entry.warning_count, 6);
    assert_eq!(parsed.entry.status, FileStatus::WithWarnings);
    assert_eq!(parsed.rows.len(), 3);
    assert_eq!(parsed.warnings.len(), 6);

    assert_warning_shape(
        &parsed.warnings[0],
        "file-invalid",
        "timelog_invalid_rows.csv",
        3,
        Some("Date"),
        WarningCode::CSV_INVALID_DATE,
    );
    assert_warning_shape(
        &parsed.warnings[1],
        "file-invalid",
        "timelog_invalid_rows.csv",
        4,
        Some("User"),
        WarningCode::CSV_EMPTY_USER,
    );
    assert_warning_shape(
        &parsed.warnings[2],
        "file-invalid",
        "timelog_invalid_rows.csv",
        5,
        Some("Hours"),
        WarningCode::CSV_INVALID_HOURS,
    );
    assert_warning_shape(
        &parsed.warnings[3],
        "file-invalid",
        "timelog_invalid_rows.csv",
        6,
        Some("Hours"),
        WarningCode::CSV_INVALID_HOURS,
    );
    assert_warning_shape(
        &parsed.warnings[4],
        "file-invalid",
        "timelog_invalid_rows.csv",
        7,
        Some("Issue"),
        WarningCode::CSV_MISSING_TASK_CODE,
    );
    assert_warning_shape(
        &parsed.warnings[5],
        "file-invalid",
        "timelog_invalid_rows.csv",
        8,
        Some("Issue"),
        WarningCode::CSV_UNKNOWN_ISSUE_CATEGORY,
    );

    assert_eq!(parsed.rows[0].source_line, 2);
    assert_eq!(parsed.rows[0].date, date(2026, 12, 17));
    assert_eq!(parsed.rows[0].category, IssueCategory::MainWork);
    assert_eq!(parsed.rows[0].comment, "Hợp lệ 1");
    assert_close(parsed.rows[0].hours, 8.0);

    assert_eq!(parsed.rows[1].source_line, 9);
    assert_eq!(parsed.rows[1].category, IssueCategory::Support);
    assert_eq!(parsed.rows[1].comment, "Hợp lệ 2");
    assert_close(parsed.rows[1].hours, 1.5);

    assert_eq!(parsed.rows[2].source_line, 10);
    assert_eq!(parsed.rows[2].date, date(2026, 12, 18));
    assert_eq!(parsed.rows[2].category, IssueCategory::Waiting);
    assert_eq!(parsed.rows[2].comment, "Hợp lệ 3");
    assert_close(parsed.rows[2].hours, 0.0);

    let summaries = aggregate(&[parsed]);
    assert_eq!(summaries.len(), 2);

    let day_17 = find_summary(&summaries, "Trần Văn A", 17);
    assert_close(day_17.main_work_hours, 8.0);
    assert_close(day_17.support_hours, 1.5);
    assert_close(day_17.waiting_hours, 0.0);
    assert_close(day_17.overtime_hours, 0.0);
    assert_close(day_17.total_hours, 9.5);
    assert_eq!(day_17.comments, vec!["Hợp lệ 1", "Hợp lệ 2"]);

    let day_18 = find_summary(&summaries, "Trần Văn A", 18);
    assert_close(day_18.waiting_hours, 0.0);
    assert_close(day_18.total_hours, 0.0);
    assert_eq!(day_18.comments, vec!["Hợp lệ 3"]);
}
