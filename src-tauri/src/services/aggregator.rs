//! Aggregates parsed timelog rows by `(user, date)`.
//!
//! Implementation is scheduled for task T038.

use std::collections::BTreeMap;

use chrono::NaiveDate;

use crate::models::file::ParsedFile;
use crate::models::timelog::{DailyUserSummary, IssueCategory};

#[derive(Default)]
struct Accumulator {
    main_work_hours: f64,
    support_hours: f64,
    waiting_hours: f64,
    overtime_hours: f64,
    comments: Vec<String>,
}

/// Aggregate all rows across the given parsed files.
///
/// Files are processed in ascending `FileEntry.loaded_order`, preserving row
/// order inside each file. The returned summaries are sorted by `user` then
/// `date`.
pub fn aggregate(files: &[ParsedFile]) -> Vec<DailyUserSummary> {
    let mut ordered_files: Vec<&ParsedFile> = files.iter().collect();
    ordered_files.sort_by_key(|file| file.entry.loaded_order);

    let mut grouped: BTreeMap<(String, NaiveDate), Accumulator> = BTreeMap::new();

    for file in ordered_files {
        for row in &file.rows {
            let accumulator = grouped
                .entry((row.user.clone(), row.date))
                .or_default();

            match row.category {
                IssueCategory::MainWork => accumulator.main_work_hours += row.hours,
                IssueCategory::Support => accumulator.support_hours += row.hours,
                IssueCategory::Waiting => accumulator.waiting_hours += row.hours,
                IssueCategory::Overtime => accumulator.overtime_hours += row.hours,
            }

            let comment = row.comment.trim();
            if !comment.is_empty() {
                accumulator.comments.push(comment.to_string());
            }
        }
    }

    grouped
        .into_iter()
        .map(|((user, date), accumulator)| {
            let total_hours = accumulator.main_work_hours
                + accumulator.support_hours
                + accumulator.waiting_hours
                + accumulator.overtime_hours;
            DailyUserSummary {
                user,
                date,
                main_work_hours: accumulator.main_work_hours,
                support_hours: accumulator.support_hours,
                waiting_hours: accumulator.waiting_hours,
                overtime_hours: accumulator.overtime_hours,
                total_hours,
                comments: accumulator.comments,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::file::{FileEntry, FileStatus, ParsedFile};
    use crate::models::timelog::{IssueCategory, TimelogRow};
    use chrono::NaiveDate;

    fn date(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, day).unwrap()
    }

    fn row(
        bytes: &str,
        file_id: &str,
        file_name: &str,
        source_line: u32,
        user: &str,
        date: NaiveDate,
        category: IssueCategory,
        comment: &str,
        hours: f64,
    ) -> TimelogRow {
        TimelogRow {
            source_file_id: file_id.to_string(),
            source_file_name: file_name.to_string(),
            source_line,
            date,
            user: user.to_string(),
            issue_raw: format!("Task #{}: {}", 3700 + source_line, bytes),
            category,
            comment: comment.to_string(),
            hours,
        }
    }

    fn parsed_file(file_id: &str, loaded_order: u32, rows: Vec<TimelogRow>) -> ParsedFile {
        let valid_row_count = rows.len() as u32;
        ParsedFile {
            entry: FileEntry {
                id: file_id.to_string(),
                file_name: format!("{file_id}.csv"),
                path: format!("C:/tmp/{file_id}.csv"),
                loaded_order,
                row_count: valid_row_count,
                valid_row_count,
                warning_count: 0,
                status: FileStatus::OK,
            },
            rows,
            warnings: Vec::new(),
        }
    }

    fn assert_close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() <= 1e-9,
            "expected {expected}, got {actual}"
        );
    }

    #[test]
    fn groups_by_user_and_date_and_sums_all_four_categories() {
        let file = parsed_file(
            "file-1",
            0,
            vec![
                row(
                    "x",
                    "file-1",
                    "file-1.csv",
                    2,
                    "Trần Văn A",
                    date(17),
                    IssueCategory::MainWork,
                    "Main",
                    4.0,
                ),
                row(
                    "x",
                    "file-1",
                    "file-1.csv",
                    3,
                    "Trần Văn A",
                    date(17),
                    IssueCategory::Support,
                    "Support",
                    1.5,
                ),
                row(
                    "x",
                    "file-1",
                    "file-1.csv",
                    4,
                    "Trần Văn A",
                    date(17),
                    IssueCategory::Waiting,
                    "Waiting",
                    0.5,
                ),
                row(
                    "x",
                    "file-1",
                    "file-1.csv",
                    5,
                    "Trần Văn A",
                    date(17),
                    IssueCategory::Overtime,
                    "Overtime",
                    2.0,
                ),
                row(
                    "x",
                    "file-1",
                    "file-1.csv",
                    6,
                    "Nguyễn Thị B",
                    date(17),
                    IssueCategory::MainWork,
                    "Other user",
                    3.25,
                ),
                row(
                    "x",
                    "file-1",
                    "file-1.csv",
                    7,
                    "Trần Văn A",
                    date(18),
                    IssueCategory::MainWork,
                    "Other date",
                    8.0,
                ),
            ],
        );

        let summaries = aggregate(&[file]);
        assert_eq!(summaries.len(), 3);

        assert_eq!(summaries[0].user, "Nguyễn Thị B");
        assert_eq!(summaries[0].date, date(17));
        assert_eq!(summaries[0].main_work_hours, 3.25);
        assert_eq!(summaries[0].support_hours, 0.0);
        assert_eq!(summaries[0].waiting_hours, 0.0);
        assert_eq!(summaries[0].overtime_hours, 0.0);
        assert_eq!(summaries[0].total_hours, 3.25);

        assert_eq!(summaries[1].user, "Trần Văn A");
        assert_eq!(summaries[1].date, date(17));
        assert_close(summaries[1].main_work_hours, 4.0);
        assert_close(summaries[1].support_hours, 1.5);
        assert_close(summaries[1].waiting_hours, 0.5);
        assert_close(summaries[1].overtime_hours, 2.0);
        assert_close(summaries[1].total_hours, 8.0);

        assert_eq!(summaries[2].user, "Trần Văn A");
        assert_eq!(summaries[2].date, date(18));
        assert_close(summaries[2].total_hours, 8.0);
    }

    #[test]
    fn total_hours_always_equals_sum_of_four_categories_even_with_fractional_hours() {
        let file = parsed_file(
            "file-1",
            0,
            vec![
                row(
                    "x",
                    "file-1",
                    "file-1.csv",
                    2,
                    "User A",
                    date(17),
                    IssueCategory::MainWork,
                    "",
                    1.1,
                ),
                row(
                    "x",
                    "file-1",
                    "file-1.csv",
                    3,
                    "User A",
                    date(17),
                    IssueCategory::Support,
                    "",
                    2.2,
                ),
                row(
                    "x",
                    "file-1",
                    "file-1.csv",
                    4,
                    "User A",
                    date(17),
                    IssueCategory::Waiting,
                    "",
                    3.3,
                ),
                row(
                    "x",
                    "file-1",
                    "file-1.csv",
                    5,
                    "User A",
                    date(17),
                    IssueCategory::Overtime,
                    "",
                    4.4,
                ),
            ],
        );

        let summaries = aggregate(&[file]);
        assert_eq!(summaries.len(), 1);
        let summary = &summaries[0];
        assert_close(summary.main_work_hours, 1.1);
        assert_close(summary.support_hours, 2.2);
        assert_close(summary.waiting_hours, 3.3);
        assert_close(summary.overtime_hours, 4.4);
        assert_close(
            summary.total_hours,
            summary.main_work_hours
                + summary.support_hours
                + summary.waiting_hours
                + summary.overtime_hours,
        );
        assert_close(summary.total_hours, 11.0);
    }

    #[test]
    fn comments_follow_loaded_order_then_row_order_and_skip_empty_comments() {
        let file_order_1 = parsed_file(
            "file-b",
            1,
            vec![
                row(
                    "x",
                    "file-b",
                    "file-b.csv",
                    2,
                    "User A",
                    date(17),
                    IssueCategory::MainWork,
                    "B-line-2",
                    1.0,
                ),
                row(
                    "x",
                    "file-b",
                    "file-b.csv",
                    3,
                    "User A",
                    date(17),
                    IssueCategory::MainWork,
                    "B-line-3\nwith newline",
                    1.0,
                ),
            ],
        );
        let file_order_0 = parsed_file(
            "file-a",
            0,
            vec![
                row(
                    "x",
                    "file-a",
                    "file-a.csv",
                    2,
                    "User A",
                    date(17),
                    IssueCategory::MainWork,
                    "A-line-2",
                    1.0,
                ),
                row(
                    "x",
                    "file-a",
                    "file-a.csv",
                    3,
                    "User A",
                    date(17),
                    IssueCategory::MainWork,
                    "",
                    1.0,
                ),
                row(
                    "x",
                    "file-a",
                    "file-a.csv",
                    4,
                    "User A",
                    date(17),
                    IssueCategory::MainWork,
                    "   ",
                    1.0,
                ),
                row(
                    "x",
                    "file-a",
                    "file-a.csv",
                    5,
                    "User A",
                    date(17),
                    IssueCategory::MainWork,
                    "A-line-5",
                    1.0,
                ),
            ],
        );

        // Intentionally pass files out of loaded_order to prove sorting.
        let summaries = aggregate(&[file_order_1, file_order_0]);
        assert_eq!(summaries.len(), 1);
        assert_eq!(
            summaries[0].comments,
            vec![
                "A-line-2".to_string(),
                "A-line-5".to_string(),
                "B-line-2".to_string(),
                "B-line-3\nwith newline".to_string(),
            ]
        );
    }

    #[test]
    fn identical_rows_are_still_accumulated() {
        let identical_a = row(
            "x",
            "file-a",
            "file-a.csv",
            2,
            "User A",
            date(17),
            IssueCategory::MainWork,
            "Same",
            2.5,
        );
        let identical_b = row(
            "x",
            "file-b",
            "file-b.csv",
            2,
            "User A",
            date(17),
            IssueCategory::MainWork,
            "Same",
            2.5,
        );
        let file_a = parsed_file("file-a", 0, vec![identical_a]);
        let file_b = parsed_file("file-b", 1, vec![identical_b]);

        let summaries = aggregate(&[file_a, file_b]);
        assert_eq!(summaries.len(), 1);
        assert_close(summaries[0].main_work_hours, 5.0);
        assert_close(summaries[0].total_hours, 5.0);
        assert_eq!(summaries[0].comments, vec!["Same".to_string(), "Same".to_string()]);
    }

    #[test]
    fn zero_hour_row_still_contributes_comment() {
        let file = parsed_file(
            "file-1",
            0,
            vec![row(
                "x",
                "file-1",
                "file-1.csv",
                2,
                "User A",
                date(17),
                IssueCategory::Waiting,
                "Chờ review",
                0.0,
            )],
        );

        let summaries = aggregate(&[file]);
        assert_eq!(summaries.len(), 1);
        assert_close(summaries[0].total_hours, 0.0);
        assert_eq!(summaries[0].comments, vec!["Chờ review".to_string()]);
    }

    #[test]
    fn sorts_stably_by_user_then_date() {
        let rows = vec![
            row(
                "x",
                "file-1",
                "file-1.csv",
                2,
                "Bob",
                date(18),
                IssueCategory::MainWork,
                "",
                1.0,
            ),
            row(
                "x",
                "file-1",
                "file-1.csv",
                3,
                "Alice",
                date(18),
                IssueCategory::MainWork,
                "",
                1.0,
            ),
            row(
                "x",
                "file-1",
                "file-1.csv",
                4,
                "Bob",
                date(17),
                IssueCategory::MainWork,
                "",
                1.0,
            ),
            row(
                "x",
                "file-1",
                "file-1.csv",
                5,
                "Alice",
                date(17),
                IssueCategory::MainWork,
                "",
                1.0,
            ),
        ];
        let file = parsed_file("file-1", 0, rows);

        let summaries = aggregate(&[file]);
        let keys: Vec<(&str, NaiveDate)> = summaries
            .iter()
            .map(|summary| (summary.user.as_str(), summary.date))
            .collect();
        assert_eq!(
            keys,
            vec![
                ("Alice", date(17)),
                ("Alice", date(18)),
                ("Bob", date(17)),
                ("Bob", date(18)),
            ]
        );
    }

    #[test]
    fn empty_session_produces_no_summaries() {
        assert!(aggregate(&[]).is_empty());
    }

    #[test]
    fn user_field_remains_original_csv_user_value() {
        let file = parsed_file(
            "file-1",
            0,
            vec![row(
                "x",
                "file-1",
                "file-1.csv",
                2,
                "Nguyễn Văn Hùng",
                date(17),
                IssueCategory::MainWork,
                "Không map",
                4.0,
            )],
        );

        let summaries = aggregate(&[file]);
        assert_eq!(summaries.len(), 1);
        assert_eq!(summaries[0].user, "Nguyễn Văn Hùng");
    }
}
