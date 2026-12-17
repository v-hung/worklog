//! Write the `実績稼働時間` summary sheet.

use umya_spreadsheet::{Style, Workbook, Worksheet};

use crate::constants::excel_layout::formulas::{
    summary_d_formula, summary_e_formula, summary_f_formula, summary_g_formula,
    summary_h_formula, summary_i_formula, summary_j_formula, summary_k_formula,
    summary_m_formula, summary_total_k_formula, summary_total_m_formula,
    summary_total_sum_formula,
};
use crate::constants::excel_layout::summary::*;
use crate::constants::sheets::SHEET_SUMMARY;
use crate::error::{AppError, AppErrorCode};
use crate::excel::workbook_utils::{
    clear_rows_from, col_index_from_letter, parse_cell_coord, safe_merge, set_formula,
    set_number, set_text,
};
use crate::models::report::{EmployeePeriodSummary, MonthlyReportConfig, ReportCalendar};
use crate::services::calendar::{format_period_label, format_team_size};

fn capture_row_styles(sheet: &Worksheet, row: u32) -> (Vec<Style>, Option<f64>, Option<bool>) {
    let styles = (1..=13)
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

fn set_cell_formula_by_coord(sheet: &mut Worksheet, coord: &str, formula: &str) -> Result<(), AppError> {
    let (col, row) = parse_cell_coord(coord).ok_or_else(|| {
        AppError::new(
            AppErrorCode::InternalError,
            format!("Tọa độ ô không hợp lệ: {coord}"),
        )
    })?;
    set_formula(sheet, col, row, formula);
    Ok(())
}

/// Write the summary sheet metadata, employee rows, formulas and total row.
pub fn write_summary(
    workbook: &mut Workbook,
    config: &MonthlyReportConfig,
    employees: &[EmployeePeriodSummary],
    calendar: &ReportCalendar,
) -> Result<(), AppError> {
    let sheet = workbook.sheet_by_name_mut(SHEET_SUMMARY).map_err(|_| {
        AppError::new(
            AppErrorCode::TemplateInvalid,
            "Tệp mẫu thiếu sheet tổng hợp.",
        )
    })?;

    let (employee_styles, employee_height, employee_custom_height) =
        capture_row_styles(sheet, SUMMARY_TEMPLATE_EMPLOYEE_ROW);
    let (total_styles, total_height, total_custom_height) =
        capture_row_styles(sheet, SUMMARY_TEMPLATE_TOTAL_ROW);

    clear_rows_from(sheet, SUMMARY_FIRST_EMPLOYEE_ROW);

    // Header metadata.
    let (h4_col, h4_row) = parse_cell_coord(SUMMARY_PERIOD_VALUE_CELL).unwrap();
    set_text(
        sheet,
        h4_col,
        h4_row,
        &format_period_label(config.period_start, config.period_end),
    );
    let (l4_col, l4_row) = parse_cell_coord(SUMMARY_TEAM_SIZE_CELL).unwrap();
    set_text(
        sheet,
        l4_col,
        l4_row,
        &format_team_size(employees.len() as u32),
    );
    let (h5_col, h5_row) = parse_cell_coord(SUMMARY_STANDARD_DAYS_CELL).unwrap();
    set_number(sheet, h5_col, h5_row, f64::from(calendar.working_days));
    let (c5_col, c5_row) = parse_cell_coord(SUMMARY_DAILY_BASE_CELL).unwrap();
    set_number(sheet, c5_col, c5_row, config.standard_daily_hours);

    for (index, employee) in employees.iter().enumerate() {
        let row = SUMMARY_FIRST_EMPLOYEE_ROW + index as u32;
        apply_row_styles(
            sheet,
            row,
            &employee_styles,
            employee_height,
            employee_custom_height,
        );

        set_number(sheet, SUMMARY_COL_NO_INDEX, row, (index + 1) as f64);
        set_text(
            sheet,
            SUMMARY_COL_MEMBER_INDEX,
            row,
            &employee.mapping.short_name,
        );
        if !employee.mapping.role.is_empty() {
            set_text(sheet, SUMMARY_COL_ROLE_INDEX, row, &employee.mapping.role);
        }

        let formulas = [
            (SUMMARY_COL_STD_HOURS_INDEX, summary_d_formula(row, employee.leave_hours)),
            (
                SUMMARY_COL_MAIN_INDEX,
                summary_e_formula(row, &employee.sheet_name, employee.total_row),
            ),
            (
                SUMMARY_COL_SUPPORT_INDEX,
                summary_f_formula(row, &employee.sheet_name, employee.total_row),
            ),
            (
                SUMMARY_COL_OT_INDEX,
                summary_g_formula(row, &employee.sheet_name, employee.total_row),
            ),
            (
                SUMMARY_COL_WAITING_INDEX,
                summary_h_formula(row, &employee.sheet_name, employee.total_row),
            ),
            (SUMMARY_COL_WORK_INDEX, summary_i_formula(row)),
            (SUMMARY_COL_MD_INDEX, summary_j_formula(row)),
            (SUMMARY_COL_RATE_INDEX, summary_k_formula(row)),
            (SUMMARY_COL_STATUS_INDEX, summary_m_formula(row)),
        ];
        for (col, formula) in formulas {
            set_formula(sheet, col, row, &formula);
        }
    }

    let total_row = summary_total_row(employees.len() as u32);
    apply_row_styles(sheet, total_row, &total_styles, total_height, total_custom_height);

    let label_merge = SUMMARY_TOTAL_LABEL_RANGE.replace("{t}", &total_row.to_string());
    safe_merge(sheet, &label_merge);
    set_text(
        sheet,
        SUMMARY_COL_NO_INDEX,
        total_row,
        &summary_total_label(employees.len() as u32),
    );

    for column in SUMMARY_TOTAL_SUM_COLUMNS {
        let formula = summary_total_sum_formula(column, total_row);
        set_cell_formula_by_coord(
            sheet,
            &format!("{column}{total_row}"),
            &formula,
        )?;
    }
    set_formula(
        sheet,
        SUMMARY_COL_RATE_INDEX,
        total_row,
        &summary_total_k_formula(total_row),
    );
    set_formula(
        sheet,
        SUMMARY_COL_STATUS_INDEX,
        total_row,
        &summary_total_m_formula(total_row),
    );

    // Keep the generated column letters aligned with constants.
    let _ = col_index_from_letter(SUMMARY_COL_NO);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::excel_layout::formulas::summary_d_formula;
    use crate::constants::sheets::SHEET_SUMMARY;
    use crate::models::employee::EmployeeMapping;
    use crate::models::report::{ReportCalendar, ReportDay, ReportWeek};
    use crate::models::timelog::CategoryTotals;
    use chrono::NaiveDate;
    use umya_spreadsheet::new_file;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    fn config() -> MonthlyReportConfig {
        MonthlyReportConfig {
            year: 2026,
            month: 12,
            period_start: date(2026, 12, 14),
            period_end: date(2026, 12, 18),
            standard_daily_hours: 8.0,
            holidays: Vec::new(),
            output_dir: "C:/tmp/output".to_string(),
            template_path: None,
        }
    }

    fn calendar_with_working_days(working_days: u32) -> ReportCalendar {
        ReportCalendar {
            period_start: date(2026, 12, 14),
            period_end: date(2026, 12, 18),
            weeks: vec![ReportWeek {
                index: 1,
                start: date(2026, 12, 14),
                end: date(2026, 12, 20),
                days: vec![ReportDay {
                    date: date(2026, 12, 14),
                    day_type: crate::models::report::ReportDayType::Workday,
                    weekday_label: "月".to_string(),
                    week_label: "Week1 (月 12/14)".to_string(),
                    is_holiday: false,
                }],
            }],
            working_days,
            holiday_days: 0,
        }
    }

    fn employee(leave_hours: f64) -> EmployeePeriodSummary {
        EmployeePeriodSummary {
            mapping: EmployeeMapping {
                short_name: "HungNV".to_string(),
                full_name: "Nguyễn Văn Hùng".to_string(),
                role: "SE".to_string(),
            },
            is_unmapped: false,
            sheet_name: "TimeSheet_HungNV".to_string(),
            days: Vec::new(),
            leave_hours,
            totals: CategoryTotals::default(),
            total_row: 7,
        }
    }

    fn workbook_with_summary_sheet() -> Workbook {
        let mut workbook = new_file();
        workbook.set_sheet_name(0, SHEET_SUMMARY).unwrap();
        workbook
            .sheet_by_name_mut(SHEET_SUMMARY)
            .unwrap()
            .cell_mut(SUMMARY_DAILY_BASE_CELL)
            .set_value_number(8.0);
        workbook
    }

    #[test]
    fn writes_h5_from_calendar_working_days_for_zero_four_and_five() {
        for working_days in [0_u32, 4, 5] {
            let mut workbook = workbook_with_summary_sheet();
            let employees = vec![employee(0.0)];
            let calendar = calendar_with_working_days(working_days);

            write_summary(&mut workbook, &config(), &employees, &calendar).unwrap();

            let sheet = workbook.sheet_by_name(SHEET_SUMMARY).unwrap();
            let h5 = sheet
                .cell(SUMMARY_STANDARD_DAYS_CELL)
                .and_then(|cell| cell.value_number());
            assert_eq!(h5, Some(f64::from(working_days)));
        }
    }

    #[test]
    fn summary_employee_d_formula_keeps_h5_c5_minus_leave_contract() {
        let mut workbook = workbook_with_summary_sheet();
        let employees = vec![employee(3.75)];
        let calendar = calendar_with_working_days(5);

        write_summary(&mut workbook, &config(), &employees, &calendar).unwrap();

        let sheet = workbook.sheet_by_name(SHEET_SUMMARY).unwrap();
        let expected_d = summary_d_formula(SUMMARY_FIRST_EMPLOYEE_ROW, 3.75);
        let expected_d = expected_d.trim_start_matches('=');
        let employee_coord = format!("D{SUMMARY_FIRST_EMPLOYEE_ROW}");
        assert_eq!(
            sheet
                .cell(employee_coord.as_str())
                .map(|cell| cell.formula().to_string())
                .unwrap_or_default(),
            expected_d
        );
        let total_coord = format!("D{}", summary_total_row(1));
        assert_eq!(
            sheet
                .cell(total_coord.as_str())
                .map(|cell| cell.formula().to_string())
                .unwrap_or_default(),
            "SUM(D9:D9)"
        );
    }
}
