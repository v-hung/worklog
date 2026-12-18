//! Write the `集計_Dashboard` team summary and member rows.

use umya_spreadsheet::{Style, Workbook, Worksheet};

use crate::constants::excel_layout::dashboard::*;
use crate::constants::excel_layout::formulas::{
    dashboard_member_formulas, dashboard_team_alert_formula,
    dashboard_team_summary_formulas,
};
use crate::constants::excel_layout::summary::summary_total_row;
use crate::constants::sheets::SHEET_DASHBOARD;
use crate::error::{AppError, AppErrorCode};
use crate::excel::workbook_utils::{
    clear_rows_from, col_index_from_letter, copy_row_conditional_formats, set_formula,
    shifted_rules,
};

fn capture_row_styles(sheet: &Worksheet, row: u32) -> (Vec<Style>, Option<f64>, Option<bool>) {
    let styles = (1..=9)
        .map(|col| {
            sheet
                .cell((col, row))
                .map(|cell| cell.style().clone())
                .unwrap_or_default()
        })
        .collect();
    let height = sheet.row_dimension(row).map(|dim| dim.height());
    let custom_height = sheet.row_dimension(row).map(|dim| dim.custom_height());
    (styles, height, custom_height)
}

fn apply_row_styles(
    sheet: &mut Worksheet,
    row: u32,
    styles: &[Style],
    height: Option<f64>,
    custom_height: Option<bool>,
) {
    for (index, style) in styles.iter().enumerate() {
        let col = index as u32 + 1;
        sheet.cell_mut((col, row)).set_style(style.clone());
    }
    if let Some(height) = height {
        let dimension = sheet.row_dimension_mut(row);
        dimension.set_height(height);
        if let Some(custom) = custom_height {
            dimension.set_custom_height(custom);
        }
    }
}

/// Write team-summary row 6 and the dynamic member rows starting at row 10.
pub fn write_dashboard(workbook: &mut Workbook, employee_count: u32) -> Result<(), AppError> {
    let sheet = workbook.sheet_by_name_mut(SHEET_DASHBOARD).map_err(|_| {
        AppError::new(
            AppErrorCode::TemplateInvalid,
            "Tệp mẫu thiếu sheet Dashboard.",
        )
    })?;

    let (member_styles, member_height, member_custom_height) =
        capture_row_styles(sheet, DASHBOARD_TEMPLATE_MEMBER_STYLE_ROW);
    clear_rows_from(sheet, DASHBOARD_FIRST_MEMBER_ROW);

    let summary_total = summary_total_row(employee_count);

    for (column, formula) in dashboard_team_summary_formulas(summary_total) {
        let col = col_index_from_letter(column).ok_or_else(|| {
            AppError::new(
                AppErrorCode::InternalError,
                format!("Cột Dashboard không hợp lệ: {column}"),
            )
        })?;
        set_formula(sheet, col, DASHBOARD_TEAM_SUMMARY_ROW, &formula);
    }
    let alert_col = col_index_from_letter(DASHBOARD_TEAM_ALERT_COL).unwrap_or(DASHBOARD_TEAM_ALERT_COL_INDEX);
    set_formula(
        sheet,
        alert_col,
        DASHBOARD_TEAM_SUMMARY_ROW,
        &dashboard_team_alert_formula(summary_total),
    );

    for index in 0..employee_count {
        let dashboard_row = DASHBOARD_FIRST_MEMBER_ROW + index;
        let summary_row = crate::constants::excel_layout::summary::SUMMARY_FIRST_EMPLOYEE_ROW + index;
        apply_row_styles(
            sheet,
            dashboard_row,
            &member_styles,
            member_height,
            member_custom_height,
        );
        for (column, formula) in dashboard_member_formulas(summary_row) {
            let col = col_index_from_letter(column).ok_or_else(|| {
                AppError::new(
                    AppErrorCode::InternalError,
                    format!("Cột Dashboard không hợp lệ: {column}"),
                )
            })?;
            set_formula(sheet, col, dashboard_row, &formula);
        }
    }

    let member_rows: Vec<u32> = (0..employee_count)
        .map(|index| DASHBOARD_FIRST_MEMBER_ROW + index)
        .collect();
    copy_row_conditional_formats(
        sheet,
        DASHBOARD_TEMPLATE_MEMBER_STYLE_ROW,
        &member_rows,
        |_, rules, row| shifted_rules(rules, DASHBOARD_TEMPLATE_MEMBER_STYLE_ROW, row),
    );

    Ok(())
}
