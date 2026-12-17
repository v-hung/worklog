//! Report calendar construction: weeks, day grid, holidays and leave hours.

use std::collections::{HashMap, HashSet};

use chrono::{Datelike, Days, NaiveDate};

use crate::constants::calendar::{
    DATE_DISPLAY_FORMAT, JP_WEEKDAYS, MONTH_DAY_DISPLAY_FORMAT, TEAM_SIZE_FORMAT,
    WEEK_LABEL_FORMAT,
};
use crate::error::{AppError, AppErrorCode};
use crate::models::report::{
    MonthlyReportConfig, ReportCalendar, ReportDay, ReportDayType, ReportWeek, TimeSheetDayData,
};
use crate::models::timelog::{CategoryTotals, DailyUserSummary};

/// Validate the calendar-relevant fields of a report configuration.
pub fn validate_report_config(config: &MonthlyReportConfig) -> Result<(), AppError> {
    if !(2000..=9999).contains(&config.year) {
        return Err(AppError::new(
            AppErrorCode::InvalidReportConfig,
            "Năm báo cáo không hợp lệ (phải trong khoảng 2000..=9999).",
        ));
    }
    if !(1..=12).contains(&config.month) {
        return Err(AppError::new(
            AppErrorCode::InvalidReportConfig,
            "Tháng báo cáo không hợp lệ (phải trong khoảng 1..=12).",
        ));
    }
    if config.period_start > config.period_end {
        return Err(AppError::new(
            AppErrorCode::InvalidReportConfig,
            "Ngày bắt đầu kỳ báo cáo phải nhỏ hơn hoặc bằng ngày kết thúc.",
        ));
    }
    if !config.standard_daily_hours.is_finite() || config.standard_daily_hours <= 0.0 {
        return Err(AppError::new(
            AppErrorCode::InvalidReportConfig,
            "Giờ làm chuẩn mỗi ngày phải là số hữu hạn lớn hơn 0.",
        ));
    }
    Ok(())
}

/// Number of days in the given year/month.
pub fn days_in_month(year: i32, month: u8) -> u32 {
    if !(1..=12).contains(&month) {
        return 0;
    }
    let (next_year, next_month) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    let first_next = NaiveDate::from_ymd_opt(next_year, u32::from(next_month), 1);
    match first_next {
        Some(date) => date.pred_opt().map_or(0, |last| last.day()),
        None => 0,
    }
}

/// Default period bounds for the selected month: first day → last day.
pub fn default_period(year: i32, month: u8) -> Option<(NaiveDate, NaiveDate)> {
    let days = days_in_month(year, month);
    if days == 0 {
        return None;
    }
    let start = NaiveDate::from_ymd_opt(year, u32::from(month), 1)?;
    let end = NaiveDate::from_ymd_opt(year, u32::from(month), days)?;
    Some((start, end))
}

/// Sort ascending and remove duplicate holiday dates.
pub fn normalize_holidays(holidays: &[NaiveDate]) -> Vec<NaiveDate> {
    let mut normalized = holidays.to_vec();
    normalized.sort_unstable();
    normalized.dedup();
    normalized
}

/// Format the period label used in Summary cell `H4`.
pub fn format_period_label(start: NaiveDate, end: NaiveDate) -> String {
    format!(
        "{}->{}",
        start.format(DATE_DISPLAY_FORMAT),
        end.format(DATE_DISPLAY_FORMAT)
    )
}

/// Format the team-size label used in Summary cell `L4`.
pub fn format_team_size(count: u32) -> String {
    TEAM_SIZE_FORMAT.replace("{n}", &count.to_string())
}

/// Format one week/day label, e.g. `Week1 (月 11/02)`.
pub fn format_week_label(week_index: u32, date: NaiveDate) -> String {
    let weekday_index = date.weekday().num_days_from_monday() as usize;
    let weekday = JP_WEEKDAYS
        .get(weekday_index)
        .copied()
        .unwrap_or(JP_WEEKDAYS[0]);
    WEEK_LABEL_FORMAT
        .replace("{n}", &week_index.to_string())
        .replace("{weekday}", weekday)
        .replace("{MM}/{DD}", &date.format(MONTH_DAY_DISPLAY_FORMAT).to_string())
}

/// Build the report calendar grid: Monday–Sunday weeks clipped to the period,
/// only Monday–Friday days inside each week, holidays flagged but kept.
pub fn build_calendar(config: &MonthlyReportConfig) -> Result<ReportCalendar, AppError> {
    validate_report_config(config)?;

    let holiday_set: HashSet<NaiveDate> = normalize_holidays(&config.holidays).into_iter().collect();
    let period_start = config.period_start;
    let period_end = config.period_end;

    let start_offset = period_start.weekday().num_days_from_monday() as u64;
    let mut monday = period_start
        .checked_sub_days(Days::new(start_offset))
        .unwrap_or(period_start);

    let mut weeks: Vec<ReportWeek> = Vec::new();
    let mut working_days = 0u32;
    let mut holiday_days = 0u32;

    while monday <= period_end {
        let sunday = monday
            .checked_add_days(Days::new(6))
            .unwrap_or(period_end);
        let clipped_start = if monday < period_start {
            period_start
        } else {
            monday
        };
        let clipped_end = if sunday > period_end {
            period_end
        } else {
            sunday
        };

        let mut days: Vec<ReportDay> = Vec::new();
        if clipped_start <= clipped_end {
            let week_index = weeks.len() as u32 + 1;
            let mut cursor = clipped_start;
            while cursor <= clipped_end {
                let weekday_from_monday = cursor.weekday().num_days_from_monday();
                if weekday_from_monday <= 4 {
                    let is_holiday = holiday_set.contains(&cursor);
                    if is_holiday {
                        holiday_days += 1;
                    } else {
                        working_days += 1;
                    }
                    let weekday_label = JP_WEEKDAYS[weekday_from_monday as usize].to_string();
                    days.push(ReportDay {
                        date: cursor,
                        day_type: if is_holiday {
                            ReportDayType::Holiday
                        } else {
                            ReportDayType::Workday
                        },
                        weekday_label,
                        week_label: format_week_label(week_index, cursor),
                        is_holiday,
                    });
                }
                match cursor.checked_add_days(Days::new(1)) {
                    Some(next) => cursor = next,
                    None => break,
                }
            }
        }

        if !days.is_empty() {
            weeks.push(ReportWeek {
                index: weeks.len() as u32 + 1,
                start: clipped_start,
                end: clipped_end,
                days,
            });
        }

        match monday.checked_add_days(Days::new(7)) {
            Some(next) => monday = next,
            None => break,
        }
    }

    Ok(ReportCalendar {
        period_start,
        period_end,
        weeks,
        working_days,
        holiday_days,
    })
}

/// Data derived for one employee from their daily summaries and the calendar.
#[derive(Debug, Clone, PartialEq)]
pub struct EmployeePeriodData {
    pub days: Vec<TimeSheetDayData>,
    pub leave_hours: f64,
    pub totals: CategoryTotals,
}

/// Build the TimeSheet day rows, leave hours and category totals for one
/// employee. Holiday rows keep the calendar label but have no hours/comments
/// and never contribute to leave hours or totals.
pub fn build_employee_period_data(
    calendar: &ReportCalendar,
    summaries_by_date: &HashMap<NaiveDate, &DailyUserSummary>,
    standard_daily_hours: f64,
) -> EmployeePeriodData {
    let mut days = Vec::new();
    let mut leave_hours = 0.0;
    let mut totals = CategoryTotals::default();

    for week in &calendar.weeks {
        for day in &week.days {
            if day.is_holiday {
                days.push(TimeSheetDayData {
                    date: day.date,
                    day_type: ReportDayType::Holiday,
                    weekday_label: day.weekday_label.clone(),
                    week_label: day.week_label.clone(),
                    is_holiday: true,
                    main_work_hours: 0.0,
                    support_hours: 0.0,
                    waiting_hours: 0.0,
                    overtime_hours: 0.0,
                    total_hours: 0.0,
                    comments: Vec::new(),
                });
                continue;
            }

            if let Some(summary) = summaries_by_date.get(&day.date) {
                let total = summary.main_work_hours
                    + summary.support_hours
                    + summary.waiting_hours
                    + summary.overtime_hours;
                totals.main_work += summary.main_work_hours;
                totals.support += summary.support_hours;
                totals.waiting += summary.waiting_hours;
                totals.overtime += summary.overtime_hours;
                totals.total += total;
                let shortfall = (standard_daily_hours - total).max(0.0);
                leave_hours += shortfall;

                days.push(TimeSheetDayData {
                    date: day.date,
                    day_type: ReportDayType::Workday,
                    weekday_label: day.weekday_label.clone(),
                    week_label: day.week_label.clone(),
                    is_holiday: false,
                    main_work_hours: summary.main_work_hours,
                    support_hours: summary.support_hours,
                    waiting_hours: summary.waiting_hours,
                    overtime_hours: summary.overtime_hours,
                    total_hours: total,
                    comments: summary.comments.clone(),
                });
            } else {
                days.push(TimeSheetDayData {
                    date: day.date,
                    day_type: ReportDayType::Workday,
                    weekday_label: day.weekday_label.clone(),
                    week_label: day.week_label.clone(),
                    is_holiday: false,
                    main_work_hours: 0.0,
                    support_hours: 0.0,
                    waiting_hours: 0.0,
                    overtime_hours: 0.0,
                    total_hours: 0.0,
                    comments: Vec::new(),
                });
            }
        }
    }

    EmployeePeriodData {
        days,
        leave_hours,
        totals,
    }
}

/// Calculate leave hours for a map of day totals (only days with timelog).
pub fn calculate_leave_hours(
    calendar: &ReportCalendar,
    day_totals: &HashMap<NaiveDate, f64>,
    standard_daily_hours: f64,
) -> f64 {
    let mut leave_hours = 0.0;
    for week in &calendar.weeks {
        for day in &week.days {
            if day.is_holiday {
                continue;
            }
            if let Some(total) = day_totals.get(&day.date) {
                leave_hours += (standard_daily_hours - *total).max(0.0);
            }
        }
    }
    leave_hours
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::calendar::DEFAULT_STANDARD_DAILY_HOURS;
    use crate::error::AppErrorCode;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    fn config(
        year: i32,
        month: u8,
        start: NaiveDate,
        end: NaiveDate,
        holidays: Vec<NaiveDate>,
    ) -> MonthlyReportConfig {
        MonthlyReportConfig {
            year,
            month,
            period_start: start,
            period_end: end,
            standard_daily_hours: DEFAULT_STANDARD_DAILY_HOURS,
            holidays,
            output_dir: "C:/tmp/output".to_string(),
            template_path: None,
        }
    }

    fn assert_close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() <= 1e-9,
            "expected {expected}, got {actual}"
        );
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
            comments: vec!["c".to_string()],
        }
    }

    #[test]
    fn default_period_and_days_in_month_handle_leap_years() {
        assert_eq!(days_in_month(2026, 11), 30);
        assert_eq!(days_in_month(2026, 2), 28);
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2026, 12), 31);
        assert_eq!(days_in_month(2026, 0), 0);
        assert_eq!(
            default_period(2026, 11),
            Some((date(2026, 11, 1), date(2026, 11, 30)))
        );
        assert_eq!(default_period(2026, 13), None);
    }

    #[test]
    fn validate_rejects_invalid_configs_without_standard_days() {
        let mut invalid = config(2026, 11, date(2026, 11, 1), date(2026, 11, 30), vec![]);
        invalid.period_start = date(2026, 12, 1);
        assert_eq!(
            validate_report_config(&invalid).unwrap_err().code,
            AppErrorCode::INVALID_REPORT_CONFIG
        );

        let mut invalid_hours = config(2026, 11, date(2026, 11, 1), date(2026, 11, 30), vec![]);
        invalid_hours.standard_daily_hours = 0.0;
        assert_eq!(
            validate_report_config(&invalid_hours).unwrap_err().code,
            AppErrorCode::INVALID_REPORT_CONFIG
        );
        invalid_hours.standard_daily_hours = f64::NAN;
        assert_eq!(
            validate_report_config(&invalid_hours).unwrap_err().code,
            AppErrorCode::INVALID_REPORT_CONFIG
        );

        let mut invalid_month = config(2026, 11, date(2026, 11, 1), date(2026, 11, 30), vec![]);
        invalid_month.month = 13;
        assert_eq!(
            validate_report_config(&invalid_month).unwrap_err().code,
            AppErrorCode::INVALID_REPORT_CONFIG
        );

        let mut invalid_year = config(2026, 11, date(2026, 11, 1), date(2026, 11, 30), vec![]);
        invalid_year.year = 1999;
        assert_eq!(
            validate_report_config(&invalid_year).unwrap_err().code,
            AppErrorCode::INVALID_REPORT_CONFIG
        );
    }

    #[test]
    fn weeks_are_monday_to_sunday_clipped_and_days_are_weekdays_only() {
        let calendar = build_calendar(&config(
            2026,
            11,
            date(2026, 11, 2),
            date(2026, 12, 15),
            vec![],
        ))
        .unwrap();

        assert_eq!(calendar.period_start, date(2026, 11, 2));
        assert_eq!(calendar.period_end, date(2026, 12, 15));
        assert_eq!(calendar.weeks.len(), 7);
        assert_eq!(calendar.weeks[0].index, 1);
        assert_eq!(calendar.weeks[0].start, date(2026, 11, 2));
        assert_eq!(calendar.weeks[0].end, date(2026, 11, 8));
        assert_eq!(calendar.weeks[0].days.len(), 5);
        assert_eq!(calendar.weeks[0].days[0].date, date(2026, 11, 2));
        assert_eq!(calendar.weeks[0].days[0].weekday_label, "月");
        assert_eq!(calendar.weeks[0].days[0].week_label, "Week1 (月 11/02)");
        assert_eq!(calendar.weeks[0].days[4].weekday_label, "金");
        assert_eq!(calendar.weeks[0].days[4].week_label, "Week1 (金 11/06)");

        // Last week is clipped to Tuesday 12/15.
        let last = calendar.weeks.last().unwrap();
        assert_eq!(last.index, 7);
        assert_eq!(last.start, date(2026, 12, 14));
        assert_eq!(last.end, date(2026, 12, 15));
        assert_eq!(last.days.len(), 2);
        assert_eq!(last.days[1].date, date(2026, 12, 15));
        assert_eq!(last.days[1].weekday_label, "火");

        assert_eq!(calendar.working_days, 32);
        assert_eq!(calendar.holiday_days, 0);
        for week in &calendar.weeks {
            for day in &week.days {
                assert!(day.date.weekday().num_days_from_monday() <= 4);
            }
        }
    }

    #[test]
    fn short_first_and_last_weeks_and_weekend_only_weeks_are_skipped() {
        // Period starts on a Saturday; the first week has weekend days only
        // inside the period (none) and must be skipped. Next week starts Monday.
        let calendar = build_calendar(&config(
            2026,
            11,
            date(2026, 11, 7),
            date(2026, 11, 15),
            vec![],
        ))
        .unwrap();
        // 11/07-11/08 is weekend-only and skipped; week 1 is 11/9-11/13.
        assert_eq!(calendar.weeks.len(), 1);
        assert_eq!(calendar.weeks[0].index, 1);
        assert_eq!(calendar.weeks[0].start, date(2026, 11, 9));
        assert_eq!(calendar.weeks[0].end, date(2026, 11, 15));
        assert_eq!(calendar.weeks[0].days.len(), 5);

        // A period with only weekend days yields an empty calendar grid.
        let empty = build_calendar(&config(
            2026,
            11,
            date(2026, 11, 7),
            date(2026, 11, 8),
            vec![],
        ))
        .unwrap();
        assert!(empty.weeks.is_empty());
        assert_eq!(empty.working_days, 0);
        assert_eq!(empty.holiday_days, 0);
    }

    #[test]
    fn five_and_six_week_months_are_numbered_continuously() {
        let six_weeks = build_calendar(&config(
            2026,
            5,
            date(2026, 5, 1),
            date(2026, 5, 31),
            vec![],
        ))
        .unwrap();
        // May 2026 starts Friday and ends Sunday -> 5 clipped weeks.
        assert_eq!(six_weeks.weeks.len(), 5);
        assert_eq!(six_weeks.weeks[0].start, date(2026, 5, 1));
        assert_eq!(six_weeks.weeks[0].days.len(), 1);
        assert_eq!(six_weeks.weeks[0].days[0].week_label, "Week1 (金 05/01)");

        // A six-week custom period keeps numbering continuous.
        let six = build_calendar(&config(
            2026,
            11,
            date(2026, 10, 26),
            date(2026, 12, 6),
            vec![],
        ))
        .unwrap();
        assert_eq!(six.weeks.len(), 6);
        let indexes: Vec<u32> = six.weeks.iter().map(|w| w.index).collect();
        assert_eq!(indexes, vec![1, 2, 3, 4, 5, 6]);
        for (i, week) in six.weeks.iter().enumerate() {
            assert_eq!(week.index as usize, i + 1);
        }
        assert_eq!(six.weeks[0].days[0].week_label, "Week1 (月 10/26)");
        assert_eq!(six.weeks[5].days[0].week_label, "Week6 (月 11/30)");

        // March 2026 starts Sunday (weekend-only skipped).
        let march = build_calendar(&config(
            2026,
            3,
            date(2026, 3, 1),
            date(2026, 3, 31),
            vec![],
        ))
        .unwrap();
        assert_eq!(march.weeks.first().unwrap().index, 1);
        assert_eq!(march.weeks[0].days[0].date, date(2026, 3, 2));
    }

    #[test]
    fn holidays_on_weekdays_stay_in_grid_are_flagged_and_excluded_from_working_days() {
        let calendar = build_calendar(&config(
            2026,
            11,
            date(2026, 11, 2),
            date(2026, 12, 15),
            vec![date(2026, 11, 23), date(2026, 11, 3), date(2026, 11, 3)],
        ))
        .unwrap();

        let all_days: Vec<&ReportDay> = calendar
            .weeks
            .iter()
            .flat_map(|week| week.days.iter())
            .collect();
        let holiday = all_days
            .iter()
            .find(|day| day.date == date(2026, 11, 3))
            .unwrap();
        assert_eq!(holiday.day_type, ReportDayType::Holiday);
        assert!(holiday.is_holiday);
        assert_eq!(holiday.week_label, "Week1 (火 11/03)");
        assert_eq!(calendar.working_days, 30);
        assert_eq!(calendar.holiday_days, 2);
        let _ = all_days.iter().find(|day| day.date == date(2026, 11, 23));
    }

    #[test]
    fn holidays_outside_period_and_on_weekends_are_ignored() {
        let calendar = build_calendar(&config(
            2026,
            11,
            date(2026, 11, 2),
            date(2026, 11, 6),
            vec![date(2026, 10, 1), date(2026, 11, 7), date(2026, 11, 8)],
        ))
        .unwrap();
        assert_eq!(calendar.holiday_days, 0);
        assert_eq!(calendar.working_days, 5);
        assert_eq!(calendar.weeks.len(), 1);
        assert_eq!(calendar.weeks[0].days.len(), 5);
        assert!(calendar
            .weeks
            .iter()
            .flat_map(|week| week.days.iter())
            .all(|day| !day.is_holiday));
    }

    #[test]
    fn working_days_exclude_weekday_holidays_and_weekend_holidays_only_once() {
        // Mon 2026-12-14 .. Sun 2026-12-20: 5 weekdays. Holiday on Tue 12/15
        // (duplicated) removes one working day; holidays on Sat/Sun do not
        // subtract anything extra.
        let calendar = build_calendar(&config(
            2026,
            12,
            date(2026, 12, 14),
            date(2026, 12, 20),
            vec![
                date(2026, 12, 15),
                date(2026, 12, 15),
                date(2026, 12, 19),
                date(2026, 12, 20),
            ],
        ))
        .unwrap();
        assert_eq!(calendar.working_days, 4);
        assert_eq!(calendar.holiday_days, 1);
        assert_eq!(calendar.weeks.len(), 1);
        assert_eq!(calendar.weeks[0].days.len(), 5);
        assert_eq!(
            calendar.weeks[0]
                .days
                .iter()
                .filter(|day| day.is_holiday)
                .count(),
            1
        );
    }

    #[test]
    fn all_holiday_period_has_zero_working_days_and_counts_holiday_days() {
        let holidays = (14..=18)
            .map(|day| date(2026, 12, day))
            .collect::<Vec<_>>();
        let calendar = build_calendar(&config(
            2026,
            12,
            date(2026, 12, 14),
            date(2026, 12, 18),
            holidays,
        ))
        .unwrap();
        assert_eq!(calendar.working_days, 0);
        assert_eq!(calendar.holiday_days, 5);
        let days: Vec<&ReportDay> = calendar
            .weeks
            .iter()
            .flat_map(|week| week.days.iter())
            .collect();
        assert_eq!(days.len(), 5);
        assert!(days.iter().all(|day| day.is_holiday));
        assert!(days
            .iter()
            .all(|day| day.day_type == ReportDayType::Holiday));
    }

    #[test]
    fn normalization_formats_and_empty_calendar_helpers() {
        assert_eq!(
            normalize_holidays(&[
                date(2026, 11, 23),
                date(2026, 11, 3),
                date(2026, 11, 23)
            ]),
            vec![date(2026, 11, 3), date(2026, 11, 23)]
        );
        assert_eq!(
            format_period_label(date(2026, 11, 2), date(2026, 12, 15)),
            "2026/11/02->2026/12/15"
        );
        assert_eq!(format_team_size(10), "10名");
        assert_eq!(format_week_label(1, date(2026, 11, 2)), "Week1 (月 11/02)");

        let calendar = build_calendar(&config(
            2026,
            11,
            date(2026, 11, 7),
            date(2026, 11, 8),
            vec![],
        ))
        .unwrap();
        assert_eq!(calendar.weeks.len(), 0);
    }

    #[test]
    fn employee_days_leave_hours_ignore_holiday_weekend_and_missing_days() {
        let calendar = build_calendar(&config(
            2026,
            11,
            date(2026, 11, 2),
            date(2026, 11, 13),
            vec![date(2026, 11, 4)],
        ))
        .unwrap();
        let day2 = summary("User A", date(2026, 11, 2), 4.0, 1.0, 0.5, 0.5); // total 6.0 -> leave 2.0
        let day3 = summary("User A", date(2026, 11, 3), 5.0, 0.0, 0.0, 3.0); // total 8.0 -> leave 0
        let holiday = summary("User A", date(2026, 11, 4), 8.0, 0.0, 0.0, 0.0); // holiday ignored
        let day5 = summary("User A", date(2026, 11, 5), 2.0, 0.0, 0.0, 0.0); // total 2.0 -> leave 6.0
        let saturday = summary("User A", date(2026, 11, 7), 1.0, 0.0, 0.0, 0.0);
        let mut map = HashMap::new();
        map.insert(day2.date, &day2);
        map.insert(day3.date, &day3);
        map.insert(holiday.date, &holiday);
        map.insert(day5.date, &day5);
        map.insert(saturday.date, &saturday);

        let data = build_employee_period_data(&calendar, &map, 8.0);
        assert_eq!(data.days.len(), 10); // two Monday-Friday weeks incl. 1 holiday
        let holiday_day = data
            .days
            .iter()
            .find(|day| day.date == date(2026, 11, 4))
            .unwrap();
        assert!(holiday_day.is_holiday);
        assert_eq!(holiday_day.day_type, ReportDayType::Holiday);
        assert_close(holiday_day.total_hours, 0.0);
        assert!(holiday_day.comments.is_empty());

        assert_close(data.leave_hours, 2.0 + 0.0 + 6.0);
        assert_close(data.totals.main_work, 11.0);
        assert_close(data.totals.support, 1.0);
        assert_close(data.totals.waiting, 0.5);
        assert_close(data.totals.overtime, 3.5);
        assert_close(data.totals.total, 16.0);

        // Leave hours with a different standard (7.5h) must not hardcode 8.
        let data_75 = build_employee_period_data(&calendar, &map, 7.5);
        // day2: 1.5, day3: 0, day5: 5.5 => 7.0
        assert_close(data_75.leave_hours, 7.0);
    }

    #[test]
    fn calculate_leave_hours_only_counts_weekday_non_holiday_days_present_in_map() {
        let calendar = build_calendar(&config(
            2026,
            11,
            date(2026, 11, 2),
            date(2026, 11, 8),
            vec![date(2026, 11, 4)],
        ))
        .unwrap();
        let mut totals = HashMap::new();
        totals.insert(date(2026, 11, 2), 6.5);
        totals.insert(date(2026, 11, 4), 0.0);
        totals.insert(date(2026, 11, 7), 0.0);
        assert_close(calculate_leave_hours(&calendar, &totals, 8.0), 1.5);
        assert_close(calculate_leave_hours(&calendar, &totals, 7.5), 1.0);
        assert_close(calculate_leave_hours(&calendar, &HashMap::new(), 8.0), 0.0);
    }
}
