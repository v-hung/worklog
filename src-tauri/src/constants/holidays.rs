//! Holiday configuration constants.

/// Canonical schema version written to `holiday_config.json`.
pub const HOLIDAY_CONFIG_VERSION: u32 = 2;

/// Default name assigned to legacy v1 (dates-only) holiday entries.
pub const LEGACY_HOLIDAY_NAME: &str = "Ngày lễ";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn holiday_config_version_is_two() {
        assert_eq!(HOLIDAY_CONFIG_VERSION, 2);
    }

    #[test]
    fn legacy_holiday_name_is_non_empty_vietnamese_label() {
        assert_eq!(LEGACY_HOLIDAY_NAME, "Ngày lễ");
        assert!(!LEGACY_HOLIDAY_NAME.trim().is_empty());
    }
}
