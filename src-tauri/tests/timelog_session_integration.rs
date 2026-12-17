//! Command-level integration tests for the timelog session lifecycle.
//!
//! These tests exercise the backend service chain (import -> snapshot ->
//! remove -> recompute -> clear) without creating a Tauri window.

use std::path::PathBuf;

use chrono::NaiveDate;
use tempfile::tempdir;
use worklog_lib::error::{AppErrorCode, WarningCode};
use worklog_lib::models::file::FileStatus;
use worklog_lib::models::timelog::DailyUserSummary;
use worklog_lib::services::session_store::SessionStore;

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
fn import_multiple_files_then_remove_recompute_and_clear() {
    let mut store = SessionStore::new();
    let paths = vec![
        fixture_path("timelog_multi_users.csv"),
        fixture_path("timelog_quoted_multiline.csv"),
        fixture_path("timelog_invalid_rows.csv"),
    ];

    let imported = store.import_paths(&paths);

    assert_eq!(imported.files.len(), 3);
    assert_eq!(imported.files[0].file_name, "timelog_multi_users.csv");
    assert_eq!(imported.files[1].file_name, "timelog_quoted_multiline.csv");
    assert_eq!(imported.files[2].file_name, "timelog_invalid_rows.csv");
    assert_eq!(imported.files[0].loaded_order, 0);
    assert_eq!(imported.files[1].loaded_order, 1);
    assert_eq!(imported.files[2].loaded_order, 2);
    assert_eq!(imported.files[0].status, FileStatus::OK);
    assert_eq!(imported.files[1].status, FileStatus::OK);
    assert_eq!(imported.files[2].status, FileStatus::WithWarnings);
    assert_eq!(imported.files[2].warning_count, 6);

    // 6 warnings from the invalid file, all associated with its generated id.
    assert_eq!(imported.warnings.len(), 6);
    let invalid_file_id = &imported.files[2].id;
    assert!(imported
        .warnings
        .iter()
        .all(|warning| warning.file_id.as_deref() == Some(invalid_file_id.as_str())));
    assert_eq!(imported.warnings[0].line, 3);
    assert_eq!(imported.warnings[0].code, WarningCode::CSV_INVALID_DATE);

    // Multi-user fixture contributes 4 unique keys; quoted fixture adds comments
    // to Trần Văn A's 12/17 and 12/18 timelogs; invalid fixture adds hours to
    // Trần Văn A on both dates.
    assert_eq!(imported.summaries.len(), 4);

    let a_17 = find_summary(&imported.summaries, "Trần Văn A", 17);
    // multi: main 6.5 + support 1.5; quoted: main 3; invalid: main 8 + support 1.5
    assert_close(a_17.main_work_hours, 17.5);
    assert_close(a_17.support_hours, 3.0);
    assert_close(a_17.waiting_hours, 0.0);
    assert_close(a_17.overtime_hours, 0.0);
    assert_close(a_17.total_hours, 20.5);
    assert_eq!(
        a_17.comments,
        vec![
            "Phát triển API",
            "Hỗ trợ review",
            "Trao đổi với team, thống nhất kế hoạch",
            "Hợp lệ 1",
            "Hợp lệ 2",
        ]
    );

    let a_18 = find_summary(&imported.summaries, "Trần Văn A", 18);
    // multi: overtime 2.5; quoted: support 1.25 + waiting 0.5; invalid: waiting 0
    assert_close(a_18.support_hours, 1.25);
    assert_close(a_18.waiting_hours, 0.5);
    assert_close(a_18.overtime_hours, 2.5);
    assert_close(a_18.total_hours, 4.25);
    assert_eq!(
        a_18.comments,
        vec![
            "Hotfix production",
            "Dòng 1\nDòng \"2\"\nDòng 3",
            "Hợp lệ 3",
        ]
    );

    let b_17 = find_summary(&imported.summaries, "Nguyễn Thị B", 17);
    assert_close(b_17.waiting_hours, 2.0);
    assert_close(b_17.total_hours, 2.0);
    let b_18 = find_summary(&imported.summaries, "Nguyễn Thị B", 18);
    assert_close(b_18.main_work_hours, 14.5);
    assert_close(b_18.total_hours, 14.5);

    // Snapshot must match the returned view.
    let snapshot = store.snapshot();
    assert_eq!(snapshot.files, imported.files);
    assert_eq!(snapshot.warnings, imported.warnings);
    assert_eq!(snapshot.summaries, imported.summaries);

    // Remove the multi-user file: totals and comments from that file disappear.
    let multi_file_id = imported.files[0].id.clone();
    let after_remove_multi = store
        .remove_file(&multi_file_id)
        .expect("multi file should exist");

    assert_eq!(after_remove_multi.files.len(), 2);
    assert_eq!(after_remove_multi.files[0].file_name, "timelog_quoted_multiline.csv");
    assert_eq!(after_remove_multi.files[1].file_name, "timelog_invalid_rows.csv");
    assert!(after_remove_multi
        .files
        .iter()
        .all(|file| file.id != multi_file_id));

    let a_17 = find_summary(&after_remove_multi.summaries, "Trần Văn A", 17);
    // quoted main 3 + invalid main 8 + support 1.5
    assert_close(a_17.main_work_hours, 11.0);
    assert_close(a_17.support_hours, 1.5);
    assert_close(a_17.total_hours, 12.5);
    assert_eq!(
        a_17.comments,
        vec![
            "Trao đổi với team, thống nhất kế hoạch",
            "Hợp lệ 1",
            "Hợp lệ 2",
        ]
    );

    let a_18 = find_summary(&after_remove_multi.summaries, "Trần Văn A", 18);
    assert_close(a_18.support_hours, 1.25);
    assert_close(a_18.waiting_hours, 0.5);
    assert_close(a_18.overtime_hours, 0.0);
    assert_close(a_18.total_hours, 1.75);
    assert_eq!(
        a_18.comments,
        vec!["Dòng 1\nDòng \"2\"\nDòng 3", "Hợp lệ 3"]
    );

    // Nguyễn Thị B only existed in the removed file.
    assert!(after_remove_multi
        .summaries
        .iter()
        .all(|summary| summary.user != "Nguyễn Thị B"));

    // Remove unknown id returns FILE_NOT_FOUND and leaves valid data intact.
    let error = store
        .remove_file("does-not-exist")
        .expect_err("unknown file id must fail");
    assert_eq!(error.code, AppErrorCode::FILE_NOT_FOUND);
    assert!(!error.message.trim().is_empty());
    assert_eq!(store.snapshot().files.len(), 2);

    // Remove remaining files one by one, then clear.
    let quoted_id = after_remove_multi.files[0].id.clone();
    let after_remove_quoted = store
        .remove_file(&quoted_id)
        .expect("quoted file should exist");
    assert_eq!(after_remove_quoted.files.len(), 1);
    let a_17 = find_summary(&after_remove_quoted.summaries, "Trần Văn A", 17);
    assert_close(a_17.main_work_hours, 8.0);
    assert_close(a_17.support_hours, 1.5);
    assert_close(a_17.total_hours, 9.5);
    assert_eq!(a_17.comments, vec!["Hợp lệ 1", "Hợp lệ 2"]);

    let cleared = store.clear();
    assert!(cleared.files.is_empty());
    assert!(cleared.warnings.is_empty());
    assert!(cleared.summaries.is_empty());
    assert!(store.snapshot().files.is_empty());
}

#[test]
fn failed_files_do_not_corrupt_valid_data() {
    let temp = tempdir().expect("create temp dir");
    let broken_path = temp.path().join("broken_missing_column.csv");
    std::fs::write(
        &broken_path,
        "Date,User,Issue,Hours\n12/17/2026,User X,Task #3764: 主業務,8\n",
    )
    .expect("write broken fixture");
    let missing_path = temp.path().join("does_not_exist.csv");

    let mut store = SessionStore::new();
    let paths = vec![
        fixture_path("timelog_multi_users.csv"),
        missing_path,
        broken_path,
        fixture_path("timelog_quoted_multiline.csv"),
    ];

    let snapshot = store.import_paths(&paths);

    assert_eq!(snapshot.files.len(), 4);
    assert_eq!(snapshot.files[0].status, FileStatus::OK);
    assert_eq!(snapshot.files[1].status, FileStatus::FAILED);
    assert_eq!(snapshot.files[1].row_count, 0);
    assert_eq!(snapshot.files[1].valid_row_count, 0);
    assert_eq!(snapshot.files[1].warning_count, 1);
    assert_eq!(snapshot.files[2].status, FileStatus::FAILED);
    assert_eq!(snapshot.files[2].row_count, 0);
    assert_eq!(snapshot.files[2].valid_row_count, 0);
    assert_eq!(snapshot.files[2].warning_count, 1);
    assert_eq!(snapshot.files[3].status, FileStatus::OK);

    assert_eq!(snapshot.files[0].loaded_order, 0);
    assert_eq!(snapshot.files[1].loaded_order, 1);
    assert_eq!(snapshot.files[2].loaded_order, 2);
    assert_eq!(snapshot.files[3].loaded_order, 3);

    assert_eq!(snapshot.warnings.len(), 2);
    assert!(snapshot
        .warnings
        .iter()
        .all(|warning| warning.line == 0));

    let first_failed_id = &snapshot.files[1].id;
    let second_failed_id = &snapshot.files[2].id;

    let missing_warning = snapshot
        .warnings
        .iter()
        .find(|warning| warning.file_id.as_deref() == Some(first_failed_id.as_str()))
        .expect("warning for missing file");
    assert_eq!(missing_warning.code, WarningCode::CSV_READ_ERROR);
    assert_eq!(missing_warning.file_name, "does_not_exist.csv");
    assert_eq!(missing_warning.line, 0);
    assert!(!missing_warning.message.trim().is_empty());

    let broken_warning = snapshot
        .warnings
        .iter()
        .find(|warning| warning.file_id.as_deref() == Some(second_failed_id.as_str()))
        .expect("warning for broken file");
    assert_eq!(broken_warning.code, WarningCode::CSV_MISSING_COLUMNS);
    assert_eq!(broken_warning.file_name, "broken_missing_column.csv");
    assert_eq!(broken_warning.line, 0);
    assert!(broken_warning.message.contains("Comment"));

    // Valid files are still aggregated correctly and in loaded order.
    assert_eq!(snapshot.summaries.len(), 4);

    let a_17 = find_summary(&snapshot.summaries, "Trần Văn A", 17);
    assert_close(a_17.main_work_hours, 9.5);
    assert_close(a_17.support_hours, 1.5);
    assert_close(a_17.total_hours, 11.0);
    assert_eq!(
        a_17.comments,
        vec![
            "Phát triển API",
            "Hỗ trợ review",
            "Trao đổi với team, thống nhất kế hoạch",
        ]
    );

    let a_18 = find_summary(&snapshot.summaries, "Trần Văn A", 18);
    assert_close(a_18.support_hours, 1.25);
    assert_close(a_18.waiting_hours, 0.5);
    assert_close(a_18.overtime_hours, 2.5);
    assert_close(a_18.total_hours, 4.25);

    // Removing a failed file only removes its warning and leaves data unchanged.
    let after_remove_failed = store
        .remove_file(first_failed_id)
        .expect("failed file entry is still removable");
    assert_eq!(after_remove_failed.files.len(), 3);
    assert_eq!(after_remove_failed.warnings.len(), 1);
    assert_eq!(after_remove_failed.summaries, snapshot.summaries);
}
