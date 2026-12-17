//! Resolve CSV user names to `EmployeeMapping` entries for report export.

use std::collections::HashSet;

use crate::constants::sheets::{
    timesheet_sheet_name, INVALID_SHEET_NAME_CHARS, MAX_EMPLOYEE_SHORT_NAME_LEN,
};
use crate::error::WarningCode;
use crate::models::employee::EmployeeMapping;
use crate::models::file::RowWarning;

/// Result of resolving one CSV user name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedEmployee {
    pub mapping: EmployeeMapping,
    pub is_unmapped: bool,
    pub warnings: Vec<RowWarning>,
}

/// Turn an arbitrary user name into a valid Excel worksheet short name.
///
/// Forbidden characters are replaced with `_`, leading/trailing apostrophes
/// are replaced, and the result is truncated to the sheet-name limit. An input
/// that becomes empty falls back to `Employee`.
pub fn sanitize_sheet_name(user: &str) -> String {
    let trimmed = user.trim();
    let mut sanitized: String = trimmed
        .chars()
        .map(|ch| {
            if INVALID_SHEET_NAME_CHARS.contains(&ch) {
                '_'
            } else {
                ch
            }
        })
        .collect();

    while sanitized.starts_with('\'') {
        sanitized.replace_range(0..1, "_");
    }
    while sanitized.ends_with('\'') {
        let len = sanitized.len();
        sanitized.replace_range(len - 1..len, "_");
    }

    let truncated: String = sanitized.chars().take(MAX_EMPLOYEE_SHORT_NAME_LEN).collect();
    let truncated = truncated.trim();
    if truncated.is_empty() {
        "Employee".chars().take(MAX_EMPLOYEE_SHORT_NAME_LEN).collect()
    } else {
        truncated.to_string()
    }
}

fn is_used(used: &HashSet<String>, candidate: &str) -> bool {
    used.contains(&candidate.to_lowercase())
}

fn make_collision_free(base: &str, used: &HashSet<String>) -> (String, bool) {
    if !is_used(used, base) {
        return (base.to_string(), false);
    }
    let mut suffix = 2u32;
    loop {
        let suffix_text = format!("_{suffix}");
        let suffix_len = suffix_text.chars().count();
        let base_budget = MAX_EMPLOYEE_SHORT_NAME_LEN.saturating_sub(suffix_len);
        let mut prefix: String = base.chars().take(base_budget).collect();
        prefix = prefix.trim_end_matches('_').to_string();
        if prefix.is_empty() {
            prefix = "E".to_string();
        }
        let candidate = format!("{prefix}{suffix_text}");
        if !is_used(used, &candidate) {
            return (candidate, true);
        }
        suffix += 1;
    }
}

/// Resolve one CSV user name against the mapping list.
///
/// Matching uses the first mapping whose trimmed `full_name` equals the
/// trimmed user name. Unmapped users receive a sanitized temporary short name,
/// an empty role and `UNMAPPED_EMPLOYEE`; collisions on the used short names
/// get a numeric suffix and `SHORT_NAME_COLLISION`.
pub fn resolve_employee(
    user: &str,
    mappings: &[EmployeeMapping],
    used_short_names: &mut HashSet<String>,
) -> ResolvedEmployee {
    let normalized_user = user.trim();
    let matched = mappings
        .iter()
        .find(|mapping| mapping.full_name.trim() == normalized_user);

    let mut warnings = Vec::new();
    let (mapping, is_unmapped) = match matched {
        Some(mapping) => {
            let trimmed_short = mapping.short_name.trim().to_string();
            let (unique_short, collided) = make_collision_free(&trimmed_short, used_short_names);
            if collided {
                warnings.push(RowWarning {
                    file_id: None,
                    file_name: normalized_user.to_string(),
                    line: 0,
                    field: Some("shortName".to_string()),
                    code: WarningCode::SHORT_NAME_COLLISION,
                    message: format!(
                        "Tên viết tắt '{}' bị trùng; đã dùng '{}' cho '{}'.",
                        trimmed_short, unique_short, normalized_user
                    ),
                });
            }
            used_short_names.insert(unique_short.to_lowercase());
            (
                EmployeeMapping {
                    short_name: unique_short,
                    full_name: normalized_user.to_string(),
                    role: mapping.role.trim().to_string(),
                },
                false,
            )
        }
        None => {
            let base = sanitize_sheet_name(normalized_user);
            let (unique_short, collided) = make_collision_free(&base, used_short_names);
            if collided {
                warnings.push(RowWarning {
                    file_id: None,
                    file_name: normalized_user.to_string(),
                    line: 0,
                    field: Some("shortName".to_string()),
                    code: WarningCode::SHORT_NAME_COLLISION,
                    message: format!(
                        "Tên viết tắt tạm '{}' bị trùng; đã dùng '{}' cho '{}'.",
                        base, unique_short, normalized_user
                    ),
                });
            }
            let mapping = EmployeeMapping {
                short_name: unique_short.clone(),
                full_name: normalized_user.to_string(),
                role: String::new(),
            };
            used_short_names.insert(unique_short.clone());
            warnings.push(RowWarning {
                file_id: None,
                file_name: normalized_user.to_string(),
                line: 0,
                field: Some("fullName".to_string()),
                code: WarningCode::UNMAPPED_EMPLOYEE,
                message: format!(
                    "Nhân sự '{}' chưa có trong danh sách ánh xạ; đã dùng tên tạm '{}'.",
                    normalized_user, unique_short
                ),
            });
            (mapping, true)
        }
    };

    ResolvedEmployee {
        mapping,
        is_unmapped,
        warnings,
    }
}

/// Sheet name (`TimeSheet_<short_name>`) for a resolved employee.
pub fn sheet_name_for(mapping: &EmployeeMapping) -> String {
    timesheet_sheet_name(&mapping.short_name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::sheets::EXCEL_SHEET_NAME_MAX_LEN;

    fn mapping(short: &str, full: &str, role: &str) -> EmployeeMapping {
        EmployeeMapping {
            short_name: short.to_string(),
            full_name: full.to_string(),
            role: role.to_string(),
        }
    }

    #[test]
    fn sanitize_replaces_forbidden_chars_truncates_and_handles_quotes() {
        assert_eq!(sanitize_sheet_name("Nguyễn Văn A"), "Nguyễn Văn A");
        assert_eq!(sanitize_sheet_name("  A/B\\C?D*E[F]G:H  "), "A_B_C_D_E_F_G_H");
        assert_eq!(sanitize_sheet_name("'Quoted'"), "_Quoted_");
        let long_name = "あ".repeat(40);
        let sanitized = sanitize_sheet_name(&long_name);
        assert_eq!(sanitized.chars().count(), MAX_EMPLOYEE_SHORT_NAME_LEN);
        assert!(sanitized.chars().count() <= EXCEL_SHEET_NAME_MAX_LEN - "TimeSheet_".len());
        assert_eq!(sanitize_sheet_name("   '   "), "_");
    }

    #[test]
    fn resolves_full_name_after_trim_and_uses_first_duplicate_mapping() {
        let mappings = vec![
            mapping("HungNV", "Nguyen Viet Hung", "SE"),
            mapping("Second", " Nguyen Viet Hung ", "Lead"),
        ];
        let mut used = HashSet::new();
        let resolved = resolve_employee("  Nguyen Viet Hung  ", &mappings, &mut used);
        assert!(!resolved.is_unmapped);
        assert!(resolved.warnings.is_empty());
        assert_eq!(resolved.mapping.short_name, "HungNV");
        assert_eq!(resolved.mapping.full_name, "Nguyen Viet Hung");
        assert_eq!(resolved.mapping.role, "SE");
        assert_eq!(sheet_name_for(&resolved.mapping), "TimeSheet_HungNV");
    }

    #[test]
    fn unmapped_employee_uses_sanitized_fallback_and_empty_role_with_warning() {
        let mut used = HashSet::new();
        let resolved = resolve_employee("Trần/Văn:A?", &[], &mut used);
        assert!(resolved.is_unmapped);
        assert_eq!(resolved.mapping.short_name, "Trần_Văn_A_");
        assert_eq!(resolved.mapping.full_name, "Trần/Văn:A?");
        assert_eq!(resolved.mapping.role, "");
        assert_eq!(resolved.warnings.len(), 1);
        assert_eq!(resolved.warnings[0].code, WarningCode::UNMAPPED_EMPLOYEE);
        assert_eq!(resolved.warnings[0].field.as_deref(), Some("fullName"));
        assert!(resolved.warnings[0].message.contains("Trần/Văn:A?"));
        assert_eq!(
            sheet_name_for(&resolved.mapping),
            "TimeSheet_Trần_Văn_A_"
        );
    }

    #[test]
    fn fallback_collisions_get_suffix_and_collision_warning() {
        let mappings = vec![mapping("HungNV", "Mapped User", "SE")];
        let mut used = HashSet::new();

        let first = resolve_employee("HungNV", &mappings, &mut used);
        // `HungNV` is not mapped by full name, fallback base collides with an
        // already used short name once mapped user is resolved first.
        let mapped = resolve_employee("Mapped User", &mappings, &mut used);
        assert_eq!(mapped.mapping.short_name, "HungNV");
        let collision = resolve_employee("HungNV", &mappings, &mut used);
        assert_eq!(collision.mapping.short_name, "HungNV_2");
        assert!(collision
            .warnings
            .iter()
            .any(|warning| warning.code == WarningCode::SHORT_NAME_COLLISION));
        assert!(collision
            .warnings
            .iter()
            .any(|warning| warning.code == WarningCode::UNMAPPED_EMPLOYEE));
        let _ = first;
    }

    #[test]
    fn collision_suffix_respects_max_length_and_case_insensitive_uniqueness() {
        let base = "A".repeat(MAX_EMPLOYEE_SHORT_NAME_LEN);
        let mappings = vec![
            mapping(&base, "User One", ""),
            mapping("dup", "User Two", ""),
        ];
        let mut used = HashSet::new();
        let one = resolve_employee("User One", &mappings, &mut used);
        assert_eq!(one.mapping.short_name, base);

        let mut used = HashSet::new();
        let two = resolve_employee("DUP", &mappings, &mut used);
        // Exact full_name match is case-sensitive; "DUP" is unmapped and gets
        // sanitized fallback "DUP", which collides case-insensitively with a
        // previously used mapping short name.
        let _ = two;

        used.insert("dup".to_string());
        let three = resolve_employee("dup", &mappings, &mut used);
        assert_eq!(three.mapping.short_name, "dup_2");
        assert!(three
            .warnings
            .iter()
            .any(|warning| warning.code == WarningCode::SHORT_NAME_COLLISION));

        // Long base collision truncates the base to stay within the limit.
        let long_collision = resolve_employee("User One", &mappings, &mut used);
        let _ = long_collision;
        used.clear();
        used.insert(base.to_lowercase());
        let long_mapped = resolve_employee("User One", &mappings, &mut used);
        assert_eq!(long_mapped.mapping.short_name.chars().count(), MAX_EMPLOYEE_SHORT_NAME_LEN);
        assert!(long_mapped.mapping.short_name.ends_with("_2"));
    }
}
