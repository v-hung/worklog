//! Issue category labels and the single source of truth for CSV classification.
//!
//! The Japanese labels are defined here only; parser, aggregator and exporter
//! look them up through this module.

use crate::models::timelog::IssueCategory;

pub const CATEGORY_MAIN_WORK_LABEL: &str = "主業務";
pub const CATEGORY_SUPPORT_LABEL: &str = "サポート作業";
pub const CATEGORY_WAITING_LABEL: &str = "作業待ち";
pub const CATEGORY_OVERTIME_LABEL: &str = "残業";

/// Shared lookup table mapping each `IssueCategory` to its Japanese label.
pub const CATEGORY_LABELS: [(IssueCategory, &str); 4] = [
    (IssueCategory::MainWork, CATEGORY_MAIN_WORK_LABEL),
    (IssueCategory::Support, CATEGORY_SUPPORT_LABEL),
    (IssueCategory::Waiting, CATEGORY_WAITING_LABEL),
    (IssueCategory::Overtime, CATEGORY_OVERTIME_LABEL),
];

/// Return the Japanese label for a category.
pub const fn label_for(category: IssueCategory) -> &'static str {
    match category {
        IssueCategory::MainWork => CATEGORY_MAIN_WORK_LABEL,
        IssueCategory::Support => CATEGORY_SUPPORT_LABEL,
        IssueCategory::Waiting => CATEGORY_WAITING_LABEL,
        IssueCategory::Overtime => CATEGORY_OVERTIME_LABEL,
    }
}

/// Resolve a Japanese label (already trimmed by the caller) to its category.
pub fn category_from_label(label: &str) -> Option<IssueCategory> {
    CATEGORY_LABELS
        .iter()
        .find_map(|(category, candidate)| (*candidate == label).then_some(*category))
}

/// Alias for `category_from_label` used by parsers performing table lookups.
pub fn lookup_category(label: &str) -> Option<IssueCategory> {
    category_from_label(label)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn category_labels_match_contract() {
        assert_eq!(CATEGORY_MAIN_WORK_LABEL, "主業務");
        assert_eq!(CATEGORY_SUPPORT_LABEL, "サポート作業");
        assert_eq!(CATEGORY_WAITING_LABEL, "作業待ち");
        assert_eq!(CATEGORY_OVERTIME_LABEL, "残業");
        assert_eq!(
            CATEGORY_LABELS,
            [
                (IssueCategory::MainWork, "主業務"),
                (IssueCategory::Support, "サポート作業"),
                (IssueCategory::Waiting, "作業待ち"),
                (IssueCategory::Overtime, "残業"),
            ]
        );
    }

    #[test]
    fn label_lookup_matches_all_categories_exactly() {
        for (category, label) in CATEGORY_LABELS {
            assert_eq!(label_for(category), label);
            assert_eq!(category_from_label(label), Some(category));
            assert_eq!(lookup_category(label), Some(category));
        }

        assert_eq!(category_from_label("主業務 "), None);
        assert_eq!(category_from_label("Unknown"), None);
        assert_eq!(lookup_category(""), None);
    }
}
