//! Evaluation status strings, COUNTIF keywords and warning thresholds.

/// Full status text used in status formulas (`M` column).
pub const STATUS_WARNING: &str = "【要警戒 / Cảnh báo】";
pub const STATUS_CAUTION: &str = "【要注意 / Lưu ý】";
pub const STATUS_GOOD: &str = "【健全 / Tốt】";

/// Keywords matched by COUNTIF wildcards against status text.
pub const WARN_KEYWORD: &str = "要警戒";
pub const CAUTION_KEYWORD: &str = "要注意";

/// Threshold for the "caution" status in the summary status formula.
pub const CAUTION_THRESHOLD: f64 = 0.85;

/// Labels used by the total-row COUNTIF summary string.
pub const WARN_LABEL_COUNT: &str = "要警戒 /";
pub const CAUTION_LABEL_COUNT: &str = "要注意";
