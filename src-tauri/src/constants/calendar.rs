//! Calendar, weekday and shared date/time formatting constants.

/// Japanese weekday labels from Monday (index 0) to Sunday (index 6).
pub const JP_WEEKDAYS: [&str; 7] = ["月", "火", "水", "木", "金", "土", "日"];

/// Human-readable week/day label format used in TimeSheet column C.
/// Example: `Week1 (月 11/02)`.
pub const WEEK_LABEL_FORMAT: &str = "Week{n} ({weekday} {MM}/{DD})";

/// Period label format used in Summary H4.
/// Example: `2026/11/02->2026/12/15`.
pub const PERIOD_FORMAT: &str = "YYYY/MM/DD->YYYY/MM/DD";

/// Team size label format used in Summary L4.
/// Example: `10名`.
pub const TEAM_SIZE_FORMAT: &str = "{n}名";

/// Default standard daily working hours (matches template cell C5).
pub const DEFAULT_STANDARD_DAILY_HOURS: f64 = 8.0;

/// Shared date display format (`YYYY/MM/DD`).
pub const DATE_DISPLAY_FORMAT: &str = "%Y/%m/%d";

/// Shared month/day display format (`MM/DD`).
pub const MONTH_DAY_DISPLAY_FORMAT: &str = "%m/%d";

/// Shared hours display format with up to four decimal places.
pub const HOURS_DISPLAY_FORMAT: &str = "0.####";

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn weekday_labels_and_formats_match_contract() {
        assert_eq!(JP_WEEKDAYS, ["月", "火", "水", "木", "金", "土", "日"]);
        assert_eq!(WEEK_LABEL_FORMAT, "Week{n} ({weekday} {MM}/{DD})");
        assert_eq!(PERIOD_FORMAT, "YYYY/MM/DD->YYYY/MM/DD");
        assert_eq!(TEAM_SIZE_FORMAT, "{n}名");
        assert_eq!(DEFAULT_STANDARD_DAILY_HOURS, 8.0);
        assert_eq!(DATE_DISPLAY_FORMAT, "%Y/%m/%d");
        assert_eq!(MONTH_DAY_DISPLAY_FORMAT, "%m/%d");
        assert_eq!(HOURS_DISPLAY_FORMAT, "0.####");
    }

    #[test]
    fn date_display_formats_render_expected_text() {
        let date = NaiveDate::from_ymd_opt(2026, 11, 2).unwrap();
        assert_eq!(date.format(DATE_DISPLAY_FORMAT).to_string(), "2026/11/02");
        assert_eq!(date.format(MONTH_DAY_DISPLAY_FORMAT).to_string(), "11/02");

        let label = WEEK_LABEL_FORMAT
            .replace("{n}", "1")
            .replace("{weekday}", JP_WEEKDAYS[0])
            .replace("{MM}/{DD}", &date.format(MONTH_DAY_DISPLAY_FORMAT).to_string());
        assert_eq!(label, "Week1 (月 11/02)");
    }
}
