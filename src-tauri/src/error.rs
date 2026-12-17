//! Application-level error and warning types shared with the frontend.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Business error returned by Tauri commands as `Result<T, AppError>`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Error, specta::Type)]
#[serde(rename_all = "camelCase")]
#[error("{message}")]
pub struct AppError {
    pub code: AppErrorCode,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
}

impl AppError {
    pub fn new(code: AppErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            details: None,
        }
    }

    pub fn with_details(
        code: AppErrorCode,
        message: impl Into<String>,
        details: serde_json::Value,
    ) -> Self {
        Self {
            code,
            message: message.into(),
            details: Some(details),
        }
    }
}

/// Typed error codes returned through `AppError.code`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AppErrorCode {
    CsvReadFailed,
    CsvMissingColumns,
    CsvImportInvalid,
    CsvExportFailed,
    MappingInvalid,
    ConfigIoError,
    HolidayConfigInvalid,
    InvalidReportConfig,
    TemplateNotFound,
    TemplateInvalid,
    NoEmployeesInPeriod,
    OutputDirNotWritable,
    OutputWriteFailed,
    FormulaUnsupported,
    RecalculationFailed,
    SheetNameInvalid,
    FileNotFound,
    InternalError,
}

impl AppErrorCode {
    /// SCREAMING_SNAKE_CASE aliases matching the JSON/contract representation.
    pub const CSV_READ_FAILED: Self = Self::CsvReadFailed;
    pub const CSV_MISSING_COLUMNS: Self = Self::CsvMissingColumns;
    pub const CSV_IMPORT_INVALID: Self = Self::CsvImportInvalid;
    pub const CSV_EXPORT_FAILED: Self = Self::CsvExportFailed;
    pub const MAPPING_INVALID: Self = Self::MappingInvalid;
    pub const CONFIG_IO_ERROR: Self = Self::ConfigIoError;
    pub const HOLIDAY_CONFIG_INVALID: Self = Self::HolidayConfigInvalid;
    pub const INVALID_REPORT_CONFIG: Self = Self::InvalidReportConfig;
    pub const TEMPLATE_NOT_FOUND: Self = Self::TemplateNotFound;
    pub const TEMPLATE_INVALID: Self = Self::TemplateInvalid;
    pub const NO_EMPLOYEES_IN_PERIOD: Self = Self::NoEmployeesInPeriod;
    pub const OUTPUT_DIR_NOT_WRITABLE: Self = Self::OutputDirNotWritable;
    pub const OUTPUT_WRITE_FAILED: Self = Self::OutputWriteFailed;
    pub const FORMULA_UNSUPPORTED: Self = Self::FormulaUnsupported;
    pub const RECALCULATION_FAILED: Self = Self::RecalculationFailed;
    pub const SHEET_NAME_INVALID: Self = Self::SheetNameInvalid;
    pub const FILE_NOT_FOUND: Self = Self::FileNotFound;
    pub const INTERNAL_ERROR: Self = Self::InternalError;

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CsvReadFailed => "CSV_READ_FAILED",
            Self::CsvMissingColumns => "CSV_MISSING_COLUMNS",
            Self::CsvImportInvalid => "CSV_IMPORT_INVALID",
            Self::CsvExportFailed => "CSV_EXPORT_FAILED",
            Self::MappingInvalid => "MAPPING_INVALID",
            Self::ConfigIoError => "CONFIG_IO_ERROR",
            Self::HolidayConfigInvalid => "HOLIDAY_CONFIG_INVALID",
            Self::InvalidReportConfig => "INVALID_REPORT_CONFIG",
            Self::TemplateNotFound => "TEMPLATE_NOT_FOUND",
            Self::TemplateInvalid => "TEMPLATE_INVALID",
            Self::NoEmployeesInPeriod => "NO_EMPLOYEES_IN_PERIOD",
            Self::OutputDirNotWritable => "OUTPUT_DIR_NOT_WRITABLE",
            Self::OutputWriteFailed => "OUTPUT_WRITE_FAILED",
            Self::FormulaUnsupported => "FORMULA_UNSUPPORTED",
            Self::RecalculationFailed => "RECALCULATION_FAILED",
            Self::SheetNameInvalid => "SHEET_NAME_INVALID",
            Self::FileNotFound => "FILE_NOT_FOUND",
            Self::InternalError => "INTERNAL_ERROR",
        }
    }
}

impl std::fmt::Display for AppErrorCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Typed warning codes attached to `RowWarning.code`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WarningCode {
    CsvReadError,
    CsvMissingColumns,
    CsvInvalidEncoding,
    CsvInvalidDate,
    CsvInvalidHours,
    CsvUnknownIssueCategory,
    CsvMissingTaskCode,
    CsvEmptyUser,
    UnmappedEmployee,
    ShortNameCollision,
}

impl WarningCode {
    /// SCREAMING_SNAKE_CASE aliases matching the JSON/contract representation.
    pub const CSV_READ_ERROR: Self = Self::CsvReadError;
    pub const CSV_MISSING_COLUMNS: Self = Self::CsvMissingColumns;
    pub const CSV_INVALID_ENCODING: Self = Self::CsvInvalidEncoding;
    pub const CSV_INVALID_DATE: Self = Self::CsvInvalidDate;
    pub const CSV_INVALID_HOURS: Self = Self::CsvInvalidHours;
    pub const CSV_UNKNOWN_ISSUE_CATEGORY: Self = Self::CsvUnknownIssueCategory;
    pub const CSV_MISSING_TASK_CODE: Self = Self::CsvMissingTaskCode;
    pub const CSV_EMPTY_USER: Self = Self::CsvEmptyUser;
    pub const UNMAPPED_EMPLOYEE: Self = Self::UnmappedEmployee;
    pub const SHORT_NAME_COLLISION: Self = Self::ShortNameCollision;

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CsvReadError => "CSV_READ_ERROR",
            Self::CsvMissingColumns => "CSV_MISSING_COLUMNS",
            Self::CsvInvalidEncoding => "CSV_INVALID_ENCODING",
            Self::CsvInvalidDate => "CSV_INVALID_DATE",
            Self::CsvInvalidHours => "CSV_INVALID_HOURS",
            Self::CsvUnknownIssueCategory => "CSV_UNKNOWN_ISSUE_CATEGORY",
            Self::CsvMissingTaskCode => "CSV_MISSING_TASK_CODE",
            Self::CsvEmptyUser => "CSV_EMPTY_USER",
            Self::UnmappedEmployee => "UNMAPPED_EMPLOYEE",
            Self::ShortNameCollision => "SHORT_NAME_COLLISION",
        }
    }
}

impl std::fmt::Display for WarningCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_error_codes_use_screaming_snake_case() {
        assert_eq!(AppErrorCode::CsvImportInvalid.as_str(), "CSV_IMPORT_INVALID");
        assert_eq!(AppErrorCode::CsvExportFailed.as_str(), "CSV_EXPORT_FAILED");
        assert_eq!(AppErrorCode::CSV_IMPORT_INVALID, AppErrorCode::CsvImportInvalid);
        assert_eq!(AppErrorCode::CSV_EXPORT_FAILED, AppErrorCode::CsvExportFailed);
        assert_eq!(
            AppErrorCode::CsvImportInvalid.to_string(),
            "CSV_IMPORT_INVALID"
        );
        assert_eq!(
            AppErrorCode::CsvExportFailed.to_string(),
            "CSV_EXPORT_FAILED"
        );

        assert_eq!(
            serde_json::to_string(&AppErrorCode::CsvImportInvalid).unwrap(),
            "\"CSV_IMPORT_INVALID\""
        );
        assert_eq!(
            serde_json::to_string(&AppErrorCode::CsvExportFailed).unwrap(),
            "\"CSV_EXPORT_FAILED\""
        );
        assert_eq!(
            serde_json::from_str::<AppErrorCode>("\"CSV_IMPORT_INVALID\"").unwrap(),
            AppErrorCode::CsvImportInvalid
        );
        assert_eq!(
            serde_json::from_str::<AppErrorCode>("\"CSV_EXPORT_FAILED\"").unwrap(),
            AppErrorCode::CsvExportFailed
        );
    }
}
