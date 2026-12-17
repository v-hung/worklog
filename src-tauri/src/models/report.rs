//! Models for report configuration, calendars and per-employee timesheet summaries.

use crate::models::employee::EmployeeMapping;
use crate::models::timelog::CategoryTotals;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

/// Default values for the initial state of the export page.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AppDefaults {
    pub template_path: String,
    pub default_output_dir: String,
    pub export_date: NaiveDate,
    pub standard_daily_hours: f64,
    pub holidays: Vec<NaiveDate>,
    pub default_mappings_count: u32,
}

/// Configuration for one monthly report export.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct MonthlyReportConfig {
    pub year: i32,
    pub month: u8,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub standard_daily_hours: f64,
    pub holidays: Vec<NaiveDate>,
    pub output_dir: String,
    pub template_path: Option<String>,
}

/// Day classification inside the report calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ReportDayType {
    Workday,
    Holiday,
}

impl ReportDayType {
    /// SCREAMING_SNAKE_CASE aliases matching the JSON/contract representation.
    pub const WORKDAY: Self = Self::Workday;
    pub const HOLIDAY: Self = Self::Holiday;
}

/// One Monday–Friday day in the report calendar grid.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ReportDay {
    pub date: NaiveDate,
    pub day_type: ReportDayType,
    pub weekday_label: String,
    pub week_label: String,
    pub is_holiday: bool,
}

/// One Monday–Sunday week clipped to the report period.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ReportWeek {
    pub index: u32,
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub days: Vec<ReportDay>,
}

/// Report calendar preview with weeks, working days and holiday counts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ReportCalendar {
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub weeks: Vec<ReportWeek>,
    pub working_days: u32,
    pub holiday_days: u32,
}

/// Per-day data used to build one employee's timesheet grid row.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TimeSheetDayData {
    pub date: NaiveDate,
    pub day_type: ReportDayType,
    pub weekday_label: String,
    pub week_label: String,
    pub is_holiday: bool,
    pub main_work_hours: f64,
    pub support_hours: f64,
    pub waiting_hours: f64,
    pub overtime_hours: f64,
    pub total_hours: f64,
    pub comments: Vec<String>,
}

/// Per-employee aggregated report data used by the exporter and tests.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct EmployeePeriodSummary {
    pub mapping: EmployeeMapping,
    pub is_unmapped: bool,
    pub sheet_name: String,
    pub days: Vec<TimeSheetDayData>,
    pub leave_hours: f64,
    pub totals: CategoryTotals,
    pub total_row: u32,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::employee::EmployeeMapping;
    use crate::models::timelog::CategoryTotals;
    use serde_json::json;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    fn sample_monthly_report_config() -> MonthlyReportConfig {
        MonthlyReportConfig {
            year: 2026,
            month: 11,
            period_start: date(2026, 11, 2),
            period_end: date(2026, 12, 15),
            standard_daily_hours: 8.0,
            holidays: vec![date(2026, 11, 3), date(2026, 11, 23)],
            output_dir: "D:/worklog/output".to_string(),
            template_path: Some("D:/templates/template.xlsx".to_string()),
        }
    }

    #[test]
    fn monthly_report_config_round_trips_with_iso_dates_and_no_legacy_fields() {
        let config = sample_monthly_report_config();
        let value = serde_json::to_value(&config).unwrap();

        assert_eq!(
            value,
            json!({
                "year": 2026,
                "month": 11,
                "periodStart": "2026-11-02",
                "periodEnd": "2026-12-15",
                "standardDailyHours": 8.0,
                "holidays": ["2026-11-03", "2026-11-23"],
                "outputDir": "D:/worklog/output",
                "templatePath": "D:/templates/template.xlsx",
            })
        );
        assert!(value.get("standardDays").is_none());
        assert!(value.get("exportDate").is_none());

        let parsed: MonthlyReportConfig = serde_json::from_value(value).unwrap();
        assert_eq!(parsed, config);
        assert!(parsed.period_start <= parsed.period_end);
        assert_eq!(parsed.period_start, date(2026, 11, 2));
        assert_eq!(parsed.period_end, date(2026, 12, 15));
    }

    #[test]
    fn monthly_report_config_allows_null_template_path() {
        let config = MonthlyReportConfig {
            template_path: None,
            ..sample_monthly_report_config()
        };
        let value = serde_json::to_value(&config).unwrap();
        assert!(value["templatePath"].is_null());

        let parsed: MonthlyReportConfig = serde_json::from_value(value).unwrap();
        assert_eq!(parsed, config);
        assert_eq!(parsed.template_path, None);
    }

    #[test]
    fn app_defaults_keeps_export_date_only_as_ui_hint() {
        let defaults = AppDefaults {
            template_path: "D:/templates/template.xlsx".to_string(),
            default_output_dir: "D:/worklog/output".to_string(),
            export_date: date(2026, 12, 17),
            standard_daily_hours: 8.0,
            holidays: vec![date(2026, 11, 3), date(2026, 11, 23)],
            default_mappings_count: 3,
        };
        let value = serde_json::to_value(&defaults).unwrap();
        assert_eq!(value["exportDate"], json!("2026-12-17"));
        assert_eq!(value["templatePath"], json!("D:/templates/template.xlsx"));
        assert_eq!(value["defaultOutputDir"], json!("D:/worklog/output"));
        assert_eq!(value["standardDailyHours"], json!(8.0));
        assert_eq!(value["holidays"], json!(["2026-11-03", "2026-11-23"]));
        assert_eq!(value["defaultMappingsCount"], json!(3));

        let parsed: AppDefaults = serde_json::from_value(value).unwrap();
        assert_eq!(parsed, defaults);
    }

    #[test]
    fn report_day_type_round_trips_with_screaming_snake_case() {
        for (day_type, expected) in [
            (ReportDayType::Workday, "\"WORKDAY\""),
            (ReportDayType::Holiday, "\"HOLIDAY\""),
        ] {
            let serialized = serde_json::to_string(&day_type).unwrap();
            assert_eq!(serialized, expected);
            let parsed: ReportDayType = serde_json::from_str(&serialized).unwrap();
            assert_eq!(parsed, day_type);
        }
        assert_eq!(ReportDayType::WORKDAY, ReportDayType::Workday);
        assert_eq!(ReportDayType::HOLIDAY, ReportDayType::Holiday);
        assert!(serde_json::from_str::<ReportDayType>("\"OFF\"").is_err());
    }

    #[test]
    fn report_calendar_models_round_trip_with_camel_case_fields() {
        let day = ReportDay {
            date: date(2026, 11, 2),
            day_type: ReportDayType::Workday,
            weekday_label: "月".to_string(),
            week_label: "Week1 (月 11/02)".to_string(),
            is_holiday: false,
        };
        let week = ReportWeek {
            index: 1,
            start: date(2026, 11, 2),
            end: date(2026, 11, 8),
            days: vec![day.clone()],
        };
        let calendar = ReportCalendar {
            period_start: date(2026, 11, 2),
            period_end: date(2026, 12, 15),
            weeks: vec![week.clone()],
            working_days: 32,
            holiday_days: 2,
        };

        let value = serde_json::to_value(&calendar).unwrap();
        assert_eq!(value["periodStart"], json!("2026-11-02"));
        assert_eq!(value["periodEnd"], json!("2026-12-15"));
        assert_eq!(value["workingDays"], json!(32));
        assert_eq!(value["holidayDays"], json!(2));
        assert_eq!(value["weeks"][0]["index"], json!(1));
        assert_eq!(value["weeks"][0]["start"], json!("2026-11-02"));
        assert_eq!(value["weeks"][0]["end"], json!("2026-11-08"));
        assert_eq!(value["weeks"][0]["days"][0]["date"], json!("2026-11-02"));
        assert_eq!(value["weeks"][0]["days"][0]["dayType"], json!("WORKDAY"));
        assert_eq!(value["weeks"][0]["days"][0]["weekdayLabel"], json!("月"));
        assert_eq!(
            value["weeks"][0]["days"][0]["weekLabel"],
            json!("Week1 (月 11/02)")
        );
        assert_eq!(value["weeks"][0]["days"][0]["isHoliday"], json!(false));

        let parsed: ReportCalendar = serde_json::from_value(value).unwrap();
        assert_eq!(parsed, calendar);
        assert_eq!(parsed.weeks[0], week);
        assert_eq!(parsed.weeks[0].days[0], day);
    }

    #[test]
    fn employee_period_summary_round_trips() {
        let day_data = TimeSheetDayData {
            date: date(2026, 11, 2),
            day_type: ReportDayType::Holiday,
            weekday_label: "月".to_string(),
            week_label: "Week1 (月 11/02)".to_string(),
            is_holiday: true,
            main_work_hours: 0.0,
            support_hours: 0.0,
            waiting_hours: 0.0,
            overtime_hours: 0.0,
            total_hours: 0.0,
            comments: Vec::new(),
        };
        let summary = EmployeePeriodSummary {
            mapping: EmployeeMapping {
                short_name: "HungNV".to_string(),
                full_name: "Nguyễn Văn Hùng".to_string(),
                role: "Lead".to_string(),
            },
            is_unmapped: false,
            sheet_name: "TimeSheet_HungNV".to_string(),
            days: vec![day_data.clone()],
            leave_hours: 1.5,
            totals: CategoryTotals {
                main_work: 10.0,
                support: 2.0,
                waiting: 0.5,
                overtime: 1.0,
                total: 13.5,
            },
            total_row: 7,
        };

        let value = serde_json::to_value(&summary).unwrap();
        assert_eq!(value["isUnmapped"], json!(false));
        assert_eq!(value["sheetName"], json!("TimeSheet_HungNV"));
        assert_eq!(value["leaveHours"], json!(1.5));
        assert_eq!(value["totalRow"], json!(7));
        assert_eq!(value["mapping"]["shortName"], json!("HungNV"));
        assert_eq!(value["days"][0]["dayType"], json!("HOLIDAY"));
        assert_eq!(value["days"][0]["mainWorkHours"], json!(0.0));
        assert_eq!(value["days"][0]["totalHours"], json!(0.0));
        assert_eq!(value["totals"]["mainWork"], json!(10.0));

        let parsed: EmployeePeriodSummary = serde_json::from_value(value).unwrap();
        assert_eq!(parsed, summary);
        assert_eq!(parsed.days[0], day_data);
    }
}
