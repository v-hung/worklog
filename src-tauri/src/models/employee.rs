//! Employee mapping domain model.

use serde::{Deserialize, Serialize};

/// Persistent mapping between a timesheet short name, full name and role.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct EmployeeMapping {
    pub short_name: String,
    pub full_name: String,
    pub role: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn employee_mapping_round_trips_with_camel_case_fields() {
        let mapping = EmployeeMapping {
            short_name: "HungNV".to_string(),
            full_name: "Nguyễn Văn Hùng".to_string(),
            role: "Team Lead".to_string(),
        };

        let value = serde_json::to_value(&mapping).unwrap();
        assert_eq!(
            value,
            json!({
                "shortName": "HungNV",
                "fullName": "Nguyễn Văn Hùng",
                "role": "Team Lead",
            })
        );

        let parsed: EmployeeMapping = serde_json::from_value(value).unwrap();
        assert_eq!(parsed, mapping);
    }

    #[test]
    fn employee_mapping_allows_empty_role_and_round_trips() {
        let mapping = EmployeeMapping {
            short_name: "AnhQTV".to_string(),
            full_name: "Trần Quốc Anh".to_string(),
            role: String::new(),
        };

        let serialized = serde_json::to_string(&mapping).unwrap();
        let parsed: EmployeeMapping = serde_json::from_str(&serialized).unwrap();
        assert_eq!(parsed, mapping);
        assert_eq!(parsed.short_name, "AnhQTV");
        assert_eq!(parsed.full_name, "Trần Quốc Anh");
        assert!(parsed.role.is_empty());
    }
}
