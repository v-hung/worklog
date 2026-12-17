//! In-memory timelog session store.

use std::path::Path;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::{AppError, AppErrorCode};
use crate::models::file::{FileEntry, ParsedFile, RowWarning};
use crate::models::timelog::DailyUserSummary;
use crate::services::aggregator::aggregate;
use crate::services::csv_parser::parse_csv_file;

/// Snapshot returned to the frontend for the current session.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TimelogSessionView {
    pub files: Vec<FileEntry>,
    pub warnings: Vec<RowWarning>,
    pub summaries: Vec<DailyUserSummary>,
}

impl Default for TimelogSessionView {
    fn default() -> Self {
        Self {
            files: Vec::new(),
            warnings: Vec::new(),
            summaries: Vec::new(),
        }
    }
}

/// Stores imported files, warnings and recomputes summaries on every change.
#[derive(Debug, Default)]
pub struct SessionStore {
    files: Vec<ParsedFile>,
}

impl SessionStore {
    pub fn new() -> Self {
        Self::default()
    }

    fn next_loaded_order(&self) -> u32 {
        self.files
            .iter()
            .map(|file| file.entry.loaded_order)
            .max()
            .map_or(0, |max| max.saturating_add(1))
    }

    fn build_snapshot(&self) -> TimelogSessionView {
        let mut ordered_files: Vec<&ParsedFile> = self.files.iter().collect();
        ordered_files.sort_by_key(|file| file.entry.loaded_order);

        let files = ordered_files
            .iter()
            .map(|file| file.entry.clone())
            .collect();
        let warnings = ordered_files
            .iter()
            .flat_map(|file| file.warnings.iter().cloned())
            .collect();
        let summaries = aggregate(&self.files);

        TimelogSessionView {
            files,
            warnings,
            summaries,
        }
    }

    /// Add an already parsed file, assigning the next `loaded_order`.
    pub fn push_parsed_file(&mut self, mut parsed: ParsedFile) -> TimelogSessionView {
        parsed.entry.loaded_order = self.next_loaded_order();
        self.files.push(parsed);
        self.build_snapshot()
    }

    /// Import CSV files from disk in the order provided.
    ///
    /// Files that cannot be read are still represented as `FAILED` entries.
    pub fn import_paths<P: AsRef<Path>>(&mut self, paths: &[P]) -> TimelogSessionView {
        for path in paths {
            let file_id = Uuid::new_v4().to_string();
            let loaded_order = self.next_loaded_order();
            let parsed = parse_csv_file(path.as_ref(), &file_id, loaded_order);
            self.files.push(parsed);
        }
        self.build_snapshot()
    }

    /// Remove a file by id and recompute all summaries.
    pub fn remove_file(&mut self, file_id: &str) -> Result<TimelogSessionView, AppError> {
        let Some(index) = self
            .files
            .iter()
            .position(|file| file.entry.id == file_id)
        else {
            return Err(AppError::new(
                AppErrorCode::FileNotFound,
                "Không tìm thấy tệp trong phiên làm việc hiện tại.",
            ));
        };
        self.files.remove(index);
        Ok(self.build_snapshot())
    }

    /// Remove every row belonging to `user` from the current session.
    ///
    /// File metadata (id/name/path/row_count/warning_count/status) and warnings
    /// are preserved; only `valid_row_count` is updated to reflect remaining
    /// rows. Unknown users are ignored so the call is idempotent.
    pub fn remove_user(&mut self, user: &str) -> TimelogSessionView {
        let target = user.trim();
        for file in &mut self.files {
            file.rows.retain(|row| row.user.trim() != target);
            file.entry.valid_row_count = file.rows.len() as u32;
        }
        self.build_snapshot()
    }

    /// Clear the entire session.
    pub fn clear(&mut self) -> TimelogSessionView {
        self.files.clear();
        self.build_snapshot()
    }

    /// Read the current snapshot without mutating the session.
    pub fn snapshot(&self) -> TimelogSessionView {
        self.build_snapshot()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::{AppErrorCode, WarningCode};
    use crate::models::file::{FileEntry, FileStatus, ParsedFile, RowWarning};
    use crate::models::timelog::{DailyUserSummary, IssueCategory, TimelogRow};
    use chrono::NaiveDate;

    fn date(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, day).unwrap()
    }

    fn row(
        file_id: &str,
        file_name: &str,
        source_line: u32,
        user: &str,
        day: u32,
        category: IssueCategory,
        comment: &str,
        hours: f64,
    ) -> TimelogRow {
        TimelogRow {
            source_file_id: file_id.to_string(),
            source_file_name: file_name.to_string(),
            source_line,
            date: date(day),
            user: user.to_string(),
            issue_raw: "Task #3764: 主業務".to_string(),
            category,
            comment: comment.to_string(),
            hours,
        }
    }

    fn warning(file_id: Option<&str>, file_name: &str, line: u32) -> RowWarning {
        RowWarning {
            file_id: file_id.map(str::to_string),
            file_name: file_name.to_string(),
            line,
            field: if line == 0 {
                None
            } else {
                Some("Date".to_string())
            },
            code: if line == 0 {
                WarningCode::CSV_MISSING_COLUMNS
            } else {
                WarningCode::CSV_INVALID_DATE
            },
            message: "Cảnh báo thử nghiệm".to_string(),
        }
    }

    fn parsed_file(
        file_id: &str,
        file_name: &str,
        loaded_order: u32,
        row_count: u32,
        status: FileStatus,
        rows: Vec<TimelogRow>,
        warnings: Vec<RowWarning>,
    ) -> ParsedFile {
        ParsedFile {
            entry: FileEntry {
                id: file_id.to_string(),
                file_name: file_name.to_string(),
                path: format!("C:/tmp/{file_name}"),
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

    fn file_with_summary(
        file_id: &str,
        loaded_order: u32,
        user: &str,
        day: u32,
        hours: f64,
        comment: &str,
    ) -> ParsedFile {
        let rows = vec![row(
            file_id,
            &format!("{file_id}.csv"),
            loaded_order + 2,
            user,
            day,
            IssueCategory::MainWork,
            comment,
            hours,
        )];
        parsed_file(
            file_id,
            &format!("{file_id}.csv"),
            loaded_order,
            1,
            FileStatus::OK,
            rows,
            Vec::new(),
        )
    }

    fn assert_close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() <= 1e-9,
            "expected {expected}, got {actual}"
        );
    }

    #[test]
    fn empty_store_snapshot_is_empty() {
        let store = SessionStore::new();
        let snapshot = store.snapshot();
        assert!(snapshot.files.is_empty());
        assert!(snapshot.warnings.is_empty());
        assert!(snapshot.summaries.is_empty());
    }

    #[test]
    fn added_files_keep_input_order_and_receive_incrementing_loaded_order() {
        let mut store = SessionStore::new();
        let first = file_with_summary("first", 99, "User A", 17, 4.0, "First");
        let second = file_with_summary("second", 99, "User B", 17, 2.0, "Second");

        store.push_parsed_file(first);
        let snapshot = store.push_parsed_file(second);

        assert_eq!(snapshot.files.len(), 2);
        assert_eq!(snapshot.files[0].id, "first");
        assert_eq!(snapshot.files[0].loaded_order, 0);
        assert_eq!(snapshot.files[1].id, "second");
        assert_eq!(snapshot.files[1].loaded_order, 1);
        assert_eq!(snapshot.summaries.len(), 2);
    }

    #[test]
    fn entry_counts_status_and_warnings_are_preserved() {
        let mut store = SessionStore::new();
        let warnings = vec![warning(Some("with-warnings"), "warnings.csv", 3)];
        let rows = vec![row(
            "with-warnings",
            "warnings.csv",
            2,
            "User A",
            17,
            IssueCategory::MainWork,
            "Valid",
            8.0,
        )];
        let parsed = parsed_file(
            "with-warnings",
            "warnings.csv",
            0,
            2,
            FileStatus::WithWarnings,
            rows,
            warnings.clone(),
        );

        let snapshot = store.push_parsed_file(parsed);
        assert_eq!(snapshot.files.len(), 1);
        let entry = &snapshot.files[0];
        assert_eq!(entry.id, "with-warnings");
        assert_eq!(entry.file_name, "warnings.csv");
        assert_eq!(entry.path, "C:/tmp/warnings.csv");
        assert_eq!(entry.loaded_order, 0);
        assert_eq!(entry.row_count, 2);
        assert_eq!(entry.valid_row_count, 1);
        assert_eq!(entry.warning_count, 1);
        assert_eq!(entry.status, FileStatus::WithWarnings);
        assert_eq!(snapshot.warnings, warnings);
    }

    #[test]
    fn failed_file_still_has_entry_and_file_level_warning() {
        let mut store = SessionStore::new();
        let file_warning = warning(Some("failed"), "failed.csv", 0);
        let failed = parsed_file(
            "failed",
            "failed.csv",
            0,
            0,
            FileStatus::Failed,
            Vec::new(),
            vec![file_warning.clone()],
        );
        let valid = file_with_summary("valid", 1, "User A", 17, 8.0, "Valid");

        let snapshot = store.push_parsed_file(failed);
        assert_eq!(snapshot.files.len(), 1);
        assert_eq!(snapshot.files[0].status, FileStatus::Failed);
        assert_eq!(snapshot.files[0].warning_count, 1);
        assert_eq!(snapshot.files[0].row_count, 0);
        assert_eq!(snapshot.files[0].valid_row_count, 0);
        assert_eq!(snapshot.warnings, vec![file_warning]);
        assert!(snapshot.summaries.is_empty());

        let snapshot = store.push_parsed_file(valid);
        assert_eq!(snapshot.files.len(), 2);
        assert_eq!(snapshot.files[1].loaded_order, 1);
        assert_eq!(snapshot.summaries.len(), 1);
        assert_close(snapshot.summaries[0].total_hours, 8.0);
    }

    #[test]
    fn removes_file_and_recomputes_summaries_and_warnings() {
        let mut store = SessionStore::new();
        let file_a = parsed_file(
            "file-a",
            "file-a.csv",
            0,
            1,
            FileStatus::WithWarnings,
            vec![row(
                "file-a",
                "file-a.csv",
                2,
                "User A",
                17,
                IssueCategory::MainWork,
                "From A",
                3.0,
            )],
            vec![warning(Some("file-a"), "file-a.csv", 3)],
        );
        let file_b = parsed_file(
            "file-b",
            "file-b.csv",
            1,
            1,
            FileStatus::OK,
            vec![row(
                "file-b",
                "file-b.csv",
                2,
                "User A",
                17,
                IssueCategory::Support,
                "From B",
                2.0,
            )],
            Vec::new(),
        );

        store.push_parsed_file(file_a);
        store.push_parsed_file(file_b);
        let snapshot = store.remove_file("file-a").expect("file-a exists");

        assert_eq!(snapshot.files.len(), 1);
        assert_eq!(snapshot.files[0].id, "file-b");
        assert!(snapshot.warnings.is_empty());
        assert_eq!(snapshot.summaries.len(), 1);
        assert_eq!(snapshot.summaries[0].user, "User A");
        assert_eq!(snapshot.summaries[0].date, date(17));
        assert_close(snapshot.summaries[0].main_work_hours, 0.0);
        assert_close(snapshot.summaries[0].support_hours, 2.0);
        assert_close(snapshot.summaries[0].total_hours, 2.0);
        assert_eq!(snapshot.summaries[0].comments, vec!["From B".to_string()]);
    }

    #[test]
    fn removing_unknown_file_returns_file_not_found() {
        let mut store = SessionStore::new();
        let error = store
            .remove_file("missing")
            .expect_err("missing file must error");
        assert_eq!(error.code, AppErrorCode::FILE_NOT_FOUND);
        assert!(!error.message.trim().is_empty());
    }

    #[test]
    fn clear_empties_session_and_snapshot() {
        let mut store = SessionStore::new();
        let file = file_with_summary("file-1", 0, "User A", 17, 8.0, "Before clear");
        store.push_parsed_file(file);

        let snapshot = store.clear();
        assert!(snapshot.files.is_empty());
        assert!(snapshot.warnings.is_empty());
        assert!(snapshot.summaries.is_empty());

        let after = store.snapshot();
        assert!(after.files.is_empty());
        assert!(after.warnings.is_empty());
        assert!(after.summaries.is_empty());
    }

    #[test]
    fn snapshot_returns_all_files_warnings_and_summaries() {
        let mut store = SessionStore::new();
        let warnings = vec![warning(Some("file-1"), "file-1.csv", 4)];
        let rows = vec![
            row(
                "file-1",
                "file-1.csv",
                2,
                "User A",
                17,
                IssueCategory::MainWork,
                "Comment A",
                4.0,
            ),
            row(
                "file-1",
                "file-1.csv",
                5,
                "User A",
                17,
                IssueCategory::Overtime,
                "Comment B",
                1.5,
            ),
        ];
        let parsed = parsed_file(
            "file-1",
            "file-1.csv",
            0,
            3,
            FileStatus::WithWarnings,
            rows,
            warnings,
        );
        store.push_parsed_file(parsed);

        let snapshot = store.snapshot();
        assert_eq!(snapshot.files.len(), 1);
        assert_eq!(snapshot.warnings.len(), 1);
        assert_eq!(snapshot.summaries.len(), 1);
        let summary: &DailyUserSummary = &snapshot.summaries[0];
        assert_eq!(summary.user, "User A");
        assert_eq!(summary.date, date(17));
        assert_close(summary.main_work_hours, 4.0);
        assert_close(summary.overtime_hours, 1.5);
        assert_close(summary.total_hours, 5.5);
        assert_eq!(
            summary.comments,
            vec!["Comment A".to_string(), "Comment B".to_string()]
        );
    }

    #[test]
    fn remove_user_filters_rows_across_files_updates_valid_row_count_and_keeps_metadata() {
        let mut store = SessionStore::new();
        let file_warnings = vec![warning(Some("file-a"), "file-a.csv", 3)];
        let file_a = parsed_file(
            "file-a",
            "file-a.csv",
            0,
            3,
            FileStatus::WithWarnings,
            vec![
                row(
                    "file-a",
                    "file-a.csv",
                    2,
                    "User A",
                    17,
                    IssueCategory::MainWork,
                    "A main",
                    3.0,
                ),
                row(
                    "file-a",
                    "file-a.csv",
                    3,
                    "User B",
                    17,
                    IssueCategory::Support,
                    "B support",
                    2.0,
                ),
                row(
                    "file-a",
                    "file-a.csv",
                    4,
                    "User A",
                    18,
                    IssueCategory::MainWork,
                    "A second",
                    4.0,
                ),
            ],
            file_warnings.clone(),
        );
        let file_b = parsed_file(
            "file-b",
            "file-b.csv",
            1,
            2,
            FileStatus::OK,
            vec![
                row(
                    "file-b",
                    "file-b.csv",
                    2,
                    "User B",
                    18,
                    IssueCategory::MainWork,
                    "B next",
                    5.0,
                ),
                row(
                    "file-b",
                    "file-b.csv",
                    3,
                    "User B",
                    17,
                    IssueCategory::MainWork,
                    "B main",
                    1.5,
                ),
            ],
            Vec::new(),
        );
        store.push_parsed_file(file_a);
        store.push_parsed_file(file_b);
        let before_files = store.snapshot().files;

        let snapshot = store.remove_user("User A");

        assert_eq!(snapshot.files.len(), 2);
        assert_eq!(snapshot.files[0].id, before_files[0].id);
        assert_eq!(snapshot.files[0].file_name, before_files[0].file_name);
        assert_eq!(snapshot.files[0].path, before_files[0].path);
        assert_eq!(snapshot.files[0].row_count, 3);
        assert_eq!(snapshot.files[0].valid_row_count, 1);
        assert_eq!(snapshot.files[0].warning_count, 1);
        assert_eq!(snapshot.files[0].status, FileStatus::WithWarnings);
        assert_eq!(snapshot.files[1].valid_row_count, 2);
        assert_eq!(snapshot.warnings, file_warnings);
        assert!(snapshot.summaries.iter().all(|summary| summary.user != "User A"));
        assert_eq!(snapshot.summaries.len(), 2);

        let b17 = snapshot
            .summaries
            .iter()
            .find(|summary| summary.user == "User B" && summary.date == date(17))
            .expect("B on 17th remains");
        assert_close(b17.support_hours, 2.0);
        assert_close(b17.main_work_hours, 1.5);
        assert_close(b17.total_hours, 3.5);
        assert_eq!(
            b17.comments,
            vec!["B support".to_string(), "B main".to_string()]
        );
        let b18 = snapshot
            .summaries
            .iter()
            .find(|summary| summary.user == "User B" && summary.date == date(18))
            .expect("B on 18th remains");
        assert_close(b18.main_work_hours, 5.0);
        assert_close(b18.total_hours, 5.0);
    }

    #[test]
    fn remove_user_is_idempotent_and_unknown_user_returns_same_snapshot() {
        let mut store = SessionStore::new();
        let file = parsed_file(
            "file-a",
            "file-a.csv",
            0,
            2,
            FileStatus::OK,
            vec![
                row(
                    "file-a",
                    "file-a.csv",
                    2,
                    "User A",
                    17,
                    IssueCategory::MainWork,
                    "A",
                    3.0,
                ),
                row(
                    "file-a",
                    "file-a.csv",
                    3,
                    "User B",
                    17,
                    IssueCategory::MainWork,
                    "B",
                    2.0,
                ),
            ],
            Vec::new(),
        );
        store.push_parsed_file(file);

        let first = store.remove_user("User A");
        let second = store.remove_user("User A");
        let unknown = store.remove_user("Không có nhân sự này");

        assert_eq!(second, first);
        assert_eq!(unknown, first);
        assert_eq!(first.summaries.len(), 1);
        assert_eq!(first.summaries[0].user, "User B");
    }

    #[test]
    fn remove_user_all_users_empties_summaries_but_keeps_files_and_warnings() {
        let mut store = SessionStore::new();
        let warnings = vec![warning(Some("file-a"), "file-a.csv", 3)];
        let file = parsed_file(
            "file-a",
            "file-a.csv",
            0,
            2,
            FileStatus::WithWarnings,
            vec![
                row(
                    "file-a",
                    "file-a.csv",
                    2,
                    "User A",
                    17,
                    IssueCategory::MainWork,
                    "A",
                    3.0,
                ),
                row(
                    "file-a",
                    "file-a.csv",
                    3,
                    "User B",
                    17,
                    IssueCategory::Support,
                    "B",
                    2.0,
                ),
            ],
            warnings.clone(),
        );
        store.push_parsed_file(file);

        let after_a = store.remove_user("User A");
        assert_eq!(after_a.summaries.len(), 1);
        assert_eq!(after_a.summaries[0].user, "User B");

        let after_b = store.remove_user("User B");
        assert!(after_b.summaries.is_empty());
        assert_eq!(after_b.files.len(), 1);
        assert_eq!(after_b.files[0].id, "file-a");
        assert_eq!(after_b.files[0].row_count, 2);
        assert_eq!(after_b.files[0].valid_row_count, 0);
        assert_eq!(after_b.files[0].warning_count, 1);
        assert_eq!(after_b.warnings, warnings);
    }
}
