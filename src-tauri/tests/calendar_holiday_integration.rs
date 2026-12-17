//! Integration tests for calendar/holiday/leave-hour scenarios.

use chrono::NaiveDate;
use worklog_lib::constants::calendar::DEFAULT_STANDARD_DAILY_HOURS;
use worklog_lib::constants::holidays::{HOLIDAY_CONFIG_VERSION, LEGACY_HOLIDAY_NAME};
use worklog_lib::error::AppErrorCode;
use worklog_lib::models::holiday::{Holiday, HolidayConfig};
use worklog_lib::models::report::{MonthlyReportConfig, ReportDayType};
use worklog_lib::models::timelog::DailyUserSummary;
use worklog_lib::services::calendar::{
    build_calendar, build_employee_period_data, calculate_leave_hours, format_period_label,
    format_team_size,
};

fn date(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).unwrap()
}

/// Build the canonical v2 holiday config as persisted by Settings.
fn holiday_config(dates: &[NaiveDate]) -> HolidayConfig {
    HolidayConfig {
        version: HOLIDAY_CONFIG_VERSION,
        holidays: dates
            .iter()
            .map(|day| Holiday {
                date: *day,
                name: LEGACY_HOLIDAY_NAME.to_string(),
            })
            .collect(),
    }
}

fn config(holiday_config: &HolidayConfig, daily_hours: f64) -> MonthlyReportConfig {
    MonthlyReportConfig {
        year: 2026,
        month: 12,
        period_start: date(2026, 12, 14),
        period_end: date(2026, 12, 20),
        standard_daily_hours: daily_hours,
        holidays: holiday_config
            .holidays
            .iter()
            .map(|holiday| holiday.date)
            .collect(),
        output_dir: "C:/tmp/out".to_string(),
        template_path: None,
    }
}

fn summary(user: &str, day: NaiveDate, main: f64, support: f64, waiting: f64, overtime: f64) -> DailyUserSummary {
    DailyUserSummary {
        user: user.to_string(),
        date: day,
        main_work_hours: main,
        support_hours: support,
        waiting_hours: waiting,
        overtime_hours: overtime,
        total_hours: main + support + waiting + overtime,
        comments: vec!["task".to_string()],
    }
}

#[test]
fn full_week_calendar_with_holiday_and_leave_hours() {
    let calendar = build_calendar(&config(&holiday_config(&[date(2026, 12, 16)]), 8.0)).unwrap();
    assert_eq!(calendar.weeks.len(), 1);
    assert_eq!(calendar.weeks[0].index, 1);
    assert_eq!(calendar.weeks[0].start, date(2026, 12, 14));
    assert_eq!(calendar.weeks[0].end, date(2026, 12, 20));
    assert_eq!(calendar.weeks[0].days.len(), 5);
    assert_eq!(calendar.working_days, 4);
    assert_eq!(calendar.holiday_days, 1);
    assert_eq!(calendar.weeks[0].days[0].week_label, "Week1 (月 12/14)");
    assert_eq!(calendar.weeks[0].days[4].week_label, "Week1 (金 12/18)");
    let holiday = &calendar.weeks[0].days[2];
    assert_eq!(holiday.date, date(2026, 12, 16));
    assert_eq!(holiday.day_type, ReportDayType::HOLIDAY);
    assert!(holiday.is_holiday);

    // Employee data: holiday data ignored, missing workday contributes no leave.
    let mon = summary("User A", date(2026, 12, 14), 5.0, 1.0, 0.0, 0.0);
    let wed_holiday = summary("User A", date(2026, 12, 16), 8.0, 0.0, 0.0, 0.0);
    let fri = summary("User A", date(2026, 12, 18), 3.0, 0.0, 0.5, 1.0);
    let mut by_date = std::collections::HashMap::new();
    by_date.insert(mon.date, &mon);
    by_date.insert(wed_holiday.date, &wed_holiday);
    by_date.insert(fri.date, &fri);
    // Tuesday/Thursday have no timelog -> no leave hours.

    let data = build_employee_period_data(&calendar, &by_date, 8.0);
    assert_eq!(data.days.len(), 5);
    assert_eq!(data.days[2].day_type, ReportDayType::HOLIDAY);
    assert!(data.days[2].is_holiday);
    assert_eq!(data.days[2].total_hours, 0.0);
    assert!(data.days[2].comments.is_empty());
    // Mon 6h -> 2h leave; Fri 4.5h -> 3.5h leave.
    assert!((data.leave_hours - 5.5).abs() <= 1e-9);
    assert!((data.totals.total - 10.5).abs() <= 1e-9);

    // Different daily standard must be honoured (not hardcoded 8).
    let data_75 = build_employee_period_data(&calendar, &by_date, 7.5);
    // Mon 6h -> 1.5; Fri 4.5h -> 3.0 => 4.5
    assert!((data_75.leave_hours - 4.5).abs() <= 1e-9);

    let mut totals = std::collections::HashMap::new();
    totals.insert(date(2026, 12, 14), 6.0);
    totals.insert(date(2026, 12, 16), 0.0);
    totals.insert(date(2026, 12, 19), 0.0); // weekend row ignored by calendar
    assert!((calculate_leave_hours(&calendar, &totals, 8.0) - 2.0).abs() <= 1e-9);
}

#[test]
fn holidays_outside_period_are_ignored_and_formats_match_contract() {
    let calendar = build_calendar(&config(
        &holiday_config(&[date(2026, 12, 1), date(2026, 12, 19), date(2026, 12, 15)]),
        8.0,
    ))
    .unwrap();
    assert_eq!(calendar.holiday_days, 1);
    assert_eq!(calendar.working_days, 4);
    assert_eq!(
        format_period_label(date(2026, 11, 2), date(2026, 12, 15)),
        "2026/11/02->2026/12/15"
    );
    assert_eq!(format_team_size(8), "8名");

    let mut overlapping = config(&holiday_config(&[]), DEFAULT_STANDARD_DAILY_HOURS);
    overlapping.period_start = date(2026, 12, 21);
    let error = build_calendar(&overlapping).unwrap_err();
    assert_eq!(error.code, AppErrorCode::INVALID_REPORT_CONFIG);

    overlapping.period_start = date(2026, 12, 1);
    overlapping.period_end = date(2026, 12, 31);
    overlapping.year = 2026;
    overlapping.month = 12;
    let month = build_calendar(&overlapping).unwrap();
    assert!(month.working_days >= 20);
}

#[test]
fn working_days_exclude_weekday_holidays_and_ignore_weekend_holiday_subtraction() {
    let calendar = build_calendar(&config(
        &holiday_config(&[
            date(2026, 12, 15),
            date(2026, 12, 15),
            date(2026, 12, 19),
            date(2026, 12, 20),
        ]),
        8.0,
    ))
    .unwrap();
    assert_eq!(calendar.working_days, 4);
    assert_eq!(calendar.holiday_days, 1);

    let all_holidays: Vec<NaiveDate> = (14..=18).map(|day| date(2026, 12, day)).collect();
    let closed = build_calendar(&config(&holiday_config(&all_holidays), 8.0)).unwrap();
    assert_eq!(closed.working_days, 0);
    assert_eq!(closed.holiday_days, 5);
    assert!(closed
        .weeks
        .iter()
        .flat_map(|week| week.days.iter())
        .all(|day| day.is_holiday));
}
