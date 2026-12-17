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
