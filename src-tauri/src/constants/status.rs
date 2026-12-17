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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_strings_thresholds_and_keywords_match_contract() {
        assert_eq!(STATUS_WARNING, "【要警戒 / Cảnh báo】");
        assert_eq!(STATUS_CAUTION, "【要注意 / Lưu ý】");
        assert_eq!(STATUS_GOOD, "【健全 / Tốt】");
        assert_eq!(WARN_KEYWORD, "要警戒");
        assert_eq!(CAUTION_KEYWORD, "要注意");
        assert_eq!(CAUTION_THRESHOLD, 0.85);
        assert_eq!(WARN_LABEL_COUNT, "要警戒 /");
        assert_eq!(CAUTION_LABEL_COUNT, "要注意");

        assert!(STATUS_WARNING.contains(WARN_KEYWORD));
        assert!(STATUS_CAUTION.contains(CAUTION_KEYWORD));
        assert!(STATUS_GOOD.contains("健全"));
    }
}
