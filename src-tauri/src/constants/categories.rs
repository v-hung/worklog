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
