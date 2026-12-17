//! Timelog domain models.

use serde::{Deserialize, Serialize};

/// Classification of a timelog row based on the Japanese label after the task code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum IssueCategory {
    MainWork,
    Support,
    Waiting,
    Overtime,
}

impl IssueCategory {
    /// SCREAMING_SNAKE_CASE aliases matching the JSON/contract representation.
    pub const MAIN_WORK: Self = Self::MainWork;
    pub const SUPPORT: Self = Self::Support;
    pub const WAITING: Self = Self::Waiting;
    pub const OVERTIME: Self = Self::Overtime;

    /// All categories in display order.
    pub const ALL: [Self; 4] = [Self::MainWork, Self::Support, Self::Waiting, Self::Overtime];
}
