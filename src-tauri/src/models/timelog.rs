//! Timelog domain models.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

/// Classification of a timelog row based on the Japanese label after the task code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum IssueCategory {
    MainWork,
    Support,
    Waiting,
    Overtime,
}

impl IssueCategory {
    /// SCREAMING_SNAKE_CASE aliases matching the JSON/contract representation.
    pub const MAIN_WORK: Self = Self::MainWork;
    pub const SUPPORT: Self = Self::Support;
    pub const WAITING: Self = Self::Waiting;
    pub const OVERTIME: Self = Self::Overtime;

    /// All categories in display order.
    pub const ALL: [Self; 4] = [Self::MainWork, Self::Support, Self::Waiting, Self::Overtime];
}

/// A valid, classified timelog row parsed from a CSV file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TimelogRow {
    pub source_file_id: String,
    pub source_file_name: String,
    pub source_line: u32,
    pub date: NaiveDate,
    pub user: String,
    pub issue_raw: String,
    pub category: IssueCategory,
    pub comment: String,
    pub hours: f64,
}

/// Aggregated hours and comments for one `(user, date)` key.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DailyUserSummary {
    pub user: String,
    pub date: NaiveDate,
    pub main_work_hours: f64,
    pub support_hours: f64,
    pub waiting_hours: f64,
    pub overtime_hours: f64,
    pub total_hours: f64,
    pub comments: Vec<String>,
}

/// Category hour totals used by timesheets and reports.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CategoryTotals {
    pub main_work: f64,
    pub support: f64,
    pub waiting: f64,
    pub overtime: f64,
    pub total: f64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use serde_json::json;

    #[test]
    fn issue_category_serializes_screaming_snake_case_and_round_trips() {
        let cases = [
            (IssueCategory::MainWork, "MAIN_WORK"),
            (IssueCategory::Support, "SUPPORT"),
            (IssueCategory::Waiting, "WAITING"),
            (IssueCategory::Overtime, "OVERTIME"),
        ];

        for (category, expected) in cases {
            let serialized = serde_json::to_string(&category).unwrap();
            assert_eq!(serialized, format!("\"{expected}\""));
            let parsed: IssueCategory = serde_json::from_str(&serialized).unwrap();
            assert_eq!(parsed, category);
        }

        assert_eq!(IssueCategory::MAIN_WORK, IssueCategory::MainWork);
        assert_eq!(IssueCategory::SUPPORT, IssueCategory::Support);
        assert_eq!(IssueCategory::WAITING, IssueCategory::Waiting);
        assert_eq!(IssueCategory::OVERTIME, IssueCategory::Overtime);
        assert_eq!(
            IssueCategory::ALL,
            [
                IssueCategory::MainWork,
                IssueCategory::Support,
                IssueCategory::Waiting,
                IssueCategory::Overtime,
            ]
        );
        assert!(serde_json::from_str::<IssueCategory>("\"UNKNOWN\"").is_err());
        assert!(serde_json::from_str::<IssueCategory>("\"main_work\"").is_err());
    }

    #[test]
    fn timelog_row_round_trips_with_contract_field_names() {
        let row = TimelogRow {
            source_file_id: "7f0d2c18-3f3e-4d6a-9b1e-2a7c4d5e6f70".to_string(),
            source_file_name: "timelog.csv".to_string(),
            source_line: 3,
            date: NaiveDate::from_ymd_opt(2026, 12, 17).unwrap(),
            user: "Nguyễn Văn A".to_string(),
            issue_raw: "Task #3764: 主業務".to_string(),
            category: IssueCategory::MainWork,
            comment: "Dòng 1\nDòng 2".to_string(),
            hours: 7.25,
        };

        let value = serde_json::to_value(&row).unwrap();
        let object = value.as_object().unwrap();
        let mut keys: Vec<&str> = object.keys().map(String::as_str).collect();
        keys.sort_unstable();
        assert_eq!(
            keys,
            [
                "category",
                "comment",
                "date",
                "hours",
                "issueRaw",
                "sourceFileId",
                "sourceFileName",
                "sourceLine",
                "user",
            ]
        );
        assert_eq!(value["sourceFileId"], json!(row.source_file_id));
        assert_eq!(value["sourceFileName"], json!("timelog.csv"));
        assert_eq!(value["sourceLine"], json!(3));
        assert_eq!(value["date"], json!("2026-12-17"));
        assert_eq!(value["user"], json!("Nguyễn Văn A"));
        assert_eq!(value["issueRaw"], json!("Task #3764: 主業務"));
        assert_eq!(value["category"], json!("MAIN_WORK"));
        assert_eq!(value["comment"], json!("Dòng 1\nDòng 2"));
        assert_eq!(value["hours"], json!(7.25));

        let parsed: TimelogRow = serde_json::from_value(value).unwrap();
        assert_eq!(parsed, row);
        assert_eq!(parsed.date, NaiveDate::from_ymd_opt(2026, 12, 17).unwrap());
    }

    #[test]
    fn daily_user_summary_round_trips() {
        let summary = DailyUserSummary {
            user: "Trần Thị B".to_string(),
            date: NaiveDate::from_ymd_opt(2026, 11, 2).unwrap(),
            main_work_hours: 4.5,
            support_hours: 1.25,
            waiting_hours: 0.5,
            overtime_hours: 2.0,
            total_hours: 8.25,
            comments: vec!["Phát triển tính năng".to_string(), "Họp\nDaily".to_string()],
        };

        let value = serde_json::to_value(&summary).unwrap();
        assert_eq!(value["user"], json!("Trần Thị B"));
        assert_eq!(value["date"], json!("2026-11-02"));
        assert_eq!(value["mainWorkHours"], json!(4.5));
        assert_eq!(value["supportHours"], json!(1.25));
        assert_eq!(value["waitingHours"], json!(0.5));
        assert_eq!(value["overtimeHours"], json!(2.0));
        assert_eq!(value["totalHours"], json!(8.25));
        assert_eq!(value["comments"], json!(["Phát triển tính năng", "Họp\nDaily"]));

        let parsed: DailyUserSummary = serde_json::from_value(value).unwrap();
        assert_eq!(parsed, summary);
        assert!(
            (parsed.main_work_hours
                + parsed.support_hours
                + parsed.waiting_hours
                + parsed.overtime_hours
                - parsed.total_hours)
                .abs()
                <= 1e-9
        );
    }

    #[test]
    fn category_totals_round_trips() {
        let totals = CategoryTotals {
            main_work: 12.5,
            support: 3.0,
            waiting: 0.5,
            overtime: 4.0,
            total: 20.0,
        };

        let value = serde_json::to_value(totals).unwrap();
        assert_eq!(value["mainWork"], json!(12.5));
        assert_eq!(value["support"], json!(3.0));
        assert_eq!(value["waiting"], json!(0.5));
        assert_eq!(value["overtime"], json!(4.0));
        assert_eq!(value["total"], json!(20.0));

        let parsed: CategoryTotals = serde_json::from_value(value).unwrap();
        assert_eq!(parsed, totals);
    }
}
