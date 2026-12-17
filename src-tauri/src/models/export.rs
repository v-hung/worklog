//! Result models returned by the Excel export command.

use crate::models::file::RowWarning;
use serde::{Deserialize, Serialize};

/// Result of a successful Excel report export.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ExportResult {
    pub output_path: String,
    pub file_name: String,
    pub sheet_names: Vec<String>,
    pub employees_exported: u32,
    pub recalculated_cells: u32,
    pub warnings: Vec<RowWarning>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::sheets::{timesheet_sheet_name, SHEET_DASHBOARD, SHEET_SUMMARY};
    use crate::error::WarningCode;
    use serde_json::json;

    #[test]
    fn export_result_round_trips_with_contract_field_names() {
        let sheet_names = vec![
            SHEET_SUMMARY.to_string(),
            SHEET_DASHBOARD.to_string(),
            timesheet_sheet_name("HungNV"),
        ];
        let result = ExportResult {
            output_path: "C:/output/report-20261217.xlsx".to_string(),
            file_name: "report-20261217.xlsx".to_string(),
            sheet_names: sheet_names.clone(),
            employees_exported: 1,
            recalculated_cells: 42,
            warnings: vec![RowWarning {
                file_id: None,
                file_name: "timelog.csv".to_string(),
                line: 0,
                field: None,
                code: WarningCode::UNMAPPED_EMPLOYEE,
                message: "Nhân sự chưa có trong danh sách ánh xạ; đã dùng tên tạm.".to_string(),
            }],
        };

        let value = serde_json::to_value(&result).unwrap();
        assert_eq!(value["outputPath"], json!(result.output_path));
        assert_eq!(value["fileName"], json!("report-20261217.xlsx"));
        assert_eq!(value["sheetNames"], json!(sheet_names));
        assert_eq!(value["employeesExported"], json!(1));
        assert_eq!(value["recalculatedCells"], json!(42));
        assert_eq!(value["warnings"][0]["code"], json!("UNMAPPED_EMPLOYEE"));

        let parsed: ExportResult = serde_json::from_value(value).unwrap();
        assert_eq!(parsed, result);
    }
}
