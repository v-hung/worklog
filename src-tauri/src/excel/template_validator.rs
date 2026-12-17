//! Template validation before export.

use std::path::Path;

use umya_spreadsheet::Workbook;

use crate::constants::excel_layout::summary::{
    SUMMARY_DAILY_BASE_CELL, SUMMARY_PERIOD_VALUE_CELL, SUMMARY_STANDARD_DAYS_CELL,
    SUMMARY_TEAM_SIZE_CELL, SUMMARY_WARNING_THRESHOLD_CELL,
};
use crate::constants::sheets::REQUIRED_TEMPLATE_SHEETS;
use crate::error::{AppError, AppErrorCode};

/// Load a template workbook from disk and validate its required structure.
///
/// The template file is only read, never modified.
pub fn load_and_validate_template(path: &Path) -> Result<Workbook, AppError> {
    if !path.exists() {
        return Err(AppError::new(
            AppErrorCode::TemplateNotFound,
            format!("Không tìm thấy tệp mẫu Excel: {}", path.display()),
        ));
    }
    if !path.is_file() {
        return Err(AppError::new(
            AppErrorCode::TemplateInvalid,
            format!("Đường dẫn mẫu Excel không phải tệp: {}", path.display()),
        ));
    }

    let workbook = umya_spreadsheet::reader::xlsx::read(path).map_err(|err| {
        AppError::new(
            AppErrorCode::TemplateInvalid,
            format!("Không thể đọc tệp mẫu Excel {}: {err}", path.display()),
        )
    })?;

    validate_template_workbook(&workbook)?;
    Ok(workbook)
}

/// Validate an already loaded template workbook.
pub fn validate_template_workbook(workbook: &Workbook) -> Result<(), AppError> {
    for sheet_name in REQUIRED_TEMPLATE_SHEETS {
        if workbook.sheet_by_name(sheet_name).is_err() {
            return Err(AppError::new(
                AppErrorCode::TemplateInvalid,
                format!("Tệp mẫu Excel thiếu sheet bắt buộc '{sheet_name}'."),
            ));
        }
    }

    let summary = workbook.sheet_by_name(crate::constants::sheets::SHEET_SUMMARY).map_err(|_| {
        AppError::new(
            AppErrorCode::TemplateInvalid,
            "Không thể đọc sheet tổng hợp trong tệp mẫu.",
        )
    })?;

    for cell in [
        SUMMARY_PERIOD_VALUE_CELL,
        SUMMARY_TEAM_SIZE_CELL,
        SUMMARY_DAILY_BASE_CELL,
        SUMMARY_STANDARD_DAYS_CELL,
        SUMMARY_WARNING_THRESHOLD_CELL,
    ] {
        if summary.cell(cell).is_none() {
            return Err(AppError::new(
                AppErrorCode::TemplateInvalid,
                format!("Tệp mẫu thiếu ô neo bắt buộc {cell} trên sheet tổng hợp."),
            ));
        }
    }

    let daily_base = summary
        .cell(SUMMARY_DAILY_BASE_CELL)
        .and_then(|cell| cell.value_number());
    if daily_base.is_none_or(|value| !value.is_finite() || value <= 0.0) {
        return Err(AppError::new(
            AppErrorCode::TemplateInvalid,
            format!(
                "Ô {SUMMARY_DAILY_BASE_CELL} trong tệp mẫu phải là số lớn hơn 0."
            ),
        ));
    }

    let threshold = summary
        .cell(SUMMARY_WARNING_THRESHOLD_CELL)
        .and_then(|cell| cell.value_number());
    if threshold.is_none_or(|value| !value.is_finite() || value <= 0.0) {
        return Err(AppError::new(
            AppErrorCode::TemplateInvalid,
            format!(
                "Ô {SUMMARY_WARNING_THRESHOLD_CELL} trong tệp mẫu phải là số lớn hơn 0."
            ),
        ));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn template_fixture() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("resources")
            .join("templates")
            .join(crate::constants::export::TEMPLATE_FILE_NAME)
    }

    #[test]
    fn missing_template_returns_template_not_found() {
        let error = load_and_validate_template(Path::new("Z:/no/such/template.xlsx"))
            .expect_err("missing template must fail");
        assert_eq!(error.code, AppErrorCode::TemplateNotFound);
    }

    #[test]
    fn valid_template_fixture_loads() {
        let workbook = load_and_validate_template(&template_fixture()).unwrap();
        assert!(workbook
            .sheet_by_name(crate::constants::sheets::SHEET_SUMMARY)
            .is_ok());
        assert!(workbook
            .sheet_by_name(crate::constants::sheets::SHEET_DASHBOARD)
            .is_ok());
        assert!(workbook
            .sheet_by_name(crate::constants::sheets::SHEET_TIMESHEET_TEMPLATE)
            .is_ok());
    }

    #[test]
    fn missing_required_sheet_and_non_positive_anchors_are_rejected() {
        let mut workbook = load_and_validate_template(&template_fixture()).unwrap();
        workbook
            .sheet_by_name_mut(crate::constants::sheets::SHEET_SUMMARY)
            .unwrap()
            .cell_mut(SUMMARY_DAILY_BASE_CELL)
            .set_value_number(0.0);
        let error = validate_template_workbook(&workbook).unwrap_err();
        assert_eq!(error.code, AppErrorCode::TemplateInvalid);

        let mut workbook = load_and_validate_template(&template_fixture()).unwrap();
        workbook
            .sheet_by_name_mut(crate::constants::sheets::SHEET_SUMMARY)
            .unwrap()
            .cell_mut(SUMMARY_WARNING_THRESHOLD_CELL)
            .set_value("not-a-number");
        let error = validate_template_workbook(&workbook).unwrap_err();
        assert_eq!(error.code, AppErrorCode::TemplateInvalid);

        let mut workbook = load_and_validate_template(&template_fixture()).unwrap();
        workbook
            .remove_sheet_by_name(crate::constants::sheets::SHEET_DASHBOARD)
            .unwrap();
        let error = validate_template_workbook(&workbook).unwrap_err();
        assert_eq!(error.code, AppErrorCode::TemplateInvalid);
    }
}
