//! Bundled resource files compiled directly into the executable.
//!
//! The Excel template and config seeds are embedded with `include_bytes!`, so a
//! standalone `worklog.exe` works without a `resources/` folder beside it.
//! Files found in the Tauri resource directory still take precedence when
//! present (installer layout / custom overrides).

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::constants::export::TEMPLATE_FILE_NAME;

/// Default Excel template compiled into the binary.
pub const TEMPLATE_XLSX: &[u8] =
    include_bytes!("../../resources/templates/実績稼働時間管理表_製造第二課.xlsx");
/// Seed employee mapping config copied into the config dir on first launch.
pub const EMPLOYEE_MAPPINGS_SEED: &[u8] =
    include_bytes!("../../resources/seed/employee_mappings.json");
/// Seed holiday config copied into the config dir on first launch.
pub const HOLIDAY_CONFIG_SEED: &[u8] = include_bytes!("../../resources/seed/holiday_config.json");

/// Ensure the embedded template exists at `<base_dir>/templates/<TEMPLATE_FILE_NAME>`.
///
/// The file is rewritten only when its bytes differ from the embedded copy
/// (first launch or after an app update). The target path is returned even if
/// the write fails, so callers surface the usual template-not-found error.
pub fn materialize_template(base_dir: &Path) -> PathBuf {
    let target = base_dir.join("templates").join(TEMPLATE_FILE_NAME);
    let up_to_date = fs::read(&target)
        .map(|existing| existing == TEMPLATE_XLSX)
        .unwrap_or(false);
    if !up_to_date {
        let _ = write_bytes_atomic(&target, TEMPLATE_XLSX);
    }
    target
}

fn write_bytes_atomic(target: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let parent = target.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent)?;
    let mut temp = tempfile::Builder::new()
        .prefix(".worklog-tpl-")
        .suffix(".xlsx")
        .tempfile_in(parent)?;
    temp.write_all(bytes)?;
    temp.as_file().sync_all().ok();
    temp.persist(target).map_err(|err| err.error)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::employee_store::load_mappings;
    use crate::services::holiday_store::load_holiday_config;

    #[test]
    fn embedded_template_is_a_valid_workbook() {
        let dir = tempfile::tempdir().unwrap();
        let path = materialize_template(dir.path());
        let workbook = crate::excel::template_validator::load_and_validate_template(&path).unwrap();
        assert!(workbook.sheet_by_name(crate::constants::sheets::SHEET_SUMMARY).is_ok());
        assert!(workbook.sheet_by_name(crate::constants::sheets::SHEET_DASHBOARD).is_ok());
    }

    #[test]
    fn embedded_seeds_parse_with_stores() {
        let dir = tempfile::tempdir().unwrap();
        let mappings_path = dir.path().join("employee_mappings.json");
        let holidays_path = dir.path().join("holiday_config.json");
        fs::write(&mappings_path, EMPLOYEE_MAPPINGS_SEED).unwrap();
        fs::write(&holidays_path, HOLIDAY_CONFIG_SEED).unwrap();

        load_mappings(&mappings_path).unwrap();
        let holidays = load_holiday_config(&holidays_path).unwrap();
        assert_eq!(holidays.holidays.len(), 23);
    }

    #[test]
    fn materialize_template_rewrites_stale_copy_and_keeps_fresh_one() {
        let dir = tempfile::tempdir().unwrap();
        let path = materialize_template(dir.path());
        assert_eq!(fs::read(&path).unwrap(), TEMPLATE_XLSX);

        // A corrupted existing file is replaced with the embedded template.
        fs::write(&path, b"stale").unwrap();
        let path = materialize_template(dir.path());
        assert_eq!(fs::read(&path).unwrap(), TEMPLATE_XLSX);
    }
}
