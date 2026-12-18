//! Build one `TimeSheet_<short_name>` sheet from the template sheet.

use std::collections::HashMap;

use chrono::NaiveDate;
use umya_spreadsheet::{Style, Workbook, Worksheet};

use crate::constants::excel_layout::formulas::{
    timesheet_day_total_recorded_formula, timesheet_day_work_formula,
    timesheet_total_sum_formulas,
};
use crate::constants::excel_layout::timesheet::*;
use crate::constants::sheets::SHEET_TIMESHEET_TEMPLATE;
use crate::error::{AppError, AppErrorCode};
use crate::excel::workbook_utils::{
    apply_solid_fill, clone_row_style, clear_rows_from, safe_merge, set_formula, set_number,
    set_text,
};
use crate::models::report::{EmployeePeriodSummary, ReportCalendar};

fn template_error(message: &str) -> AppError {
    AppError::new(AppErrorCode::TemplateInvalid, message)
}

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

fn column_index(letter: &str) -> u32 {
    crate::excel::workbook_utils::col_index_from_letter(letter)
        .unwrap_or(TIMESHEET_COL_NO_INDEX)
}

/// Add the employee's timesheet sheet to the workbook.
///
/// Holiday rows are filled grey and their merged comment cell (`J:L`) receives
/// the holiday name from `holiday_names` (looked up by date), when available.
pub fn write_timesheet(
    workbook: &mut Workbook,
    summary: &EmployeePeriodSummary,
    calendar: &ReportCalendar,
    holiday_names: &HashMap<NaiveDate, String>,
) -> Result<(), AppError> {
    let expected_days: usize = calendar.weeks.iter().map(|week| week.days.len()).sum();
    if expected_days != summary.days.len() {
        return Err(AppError::new(
            AppErrorCode::InternalError,
            "Số ngày trong tổng hợp nhân sự không khớp lịch báo cáo.",
        ));
    }
    if workbook.sheet_by_name(&summary.sheet_name).is_ok() {
        return Err(AppError::new(
            AppErrorCode::SheetNameInvalid,
            format!("Sheet '{}' đã tồn tại trong workbook.", summary.sheet_name),
        ));
    }

    let mut sheet = workbook
        .sheet_by_name(SHEET_TIMESHEET_TEMPLATE)
        .map_err(|_| {
            template_error(&format!(
                "Tệp mẫu thiếu sheet mẫu {SHEET_TIMESHEET_TEMPLATE}."
            ))
        })?
        .clone();
    sheet.set_name(summary.sheet_name.clone());

    let (day_styles, day_height, day_custom_height) =
        capture_row_styles(&sheet, TIMESHEET_TEMPLATE_DAY_STYLE_ROW);
    let (total_styles, total_height, total_custom_height) =
        capture_row_styles(&sheet, TIMESHEET_TEMPLATE_TOTAL_STYLE_ROW);

    clear_rows_from(&mut sheet, TIMESHEET_FIRST_DAY_ROW);

    let short_name = &summary.mapping.short_name;
    let mut day_offset = 0usize;

    for week in &calendar.weeks {
        let week_day_count = week.days.len() as u32;
        let week_start_row = TIMESHEET_FIRST_DAY_ROW + day_offset as u32;
        let week_end_row = week_start_row + week_day_count - 1;

        for index_in_week in 0..week.days.len() {
            let row = week_start_row + index_in_week as u32;
            let day_data = &summary.days[day_offset + index_in_week];
            apply_row_styles(
                &mut sheet,
                row,
                &day_styles,
                day_height,
                day_custom_height,
            );

            set_number(
                &mut sheet,
                TIMESHEET_COL_NO_INDEX,
                row,
                (day_offset + index_in_week + 1) as f64,
            );
            if index_in_week == 0 {
                set_text(
                    &mut sheet,
                    TIMESHEET_COL_MEMBER_INDEX,
                    row,
                    short_name,
                );
            }
            set_text(
                &mut sheet,
                TIMESHEET_COL_PERIOD_INDEX,
                row,
                &day_data.week_label,
            );

            if day_data.is_holiday {
                for column in TIMESHEET_HOLIDAY_FILL_COLUMNS {
                    apply_solid_fill(
                        &mut sheet,
                        column,
                        row,
                        TIMESHEET_HOLIDAY_FILL_ARGB,
                    );
                }
                if let Some(name) = holiday_names.get(&day_data.date) {
                    let name = name.trim();
                    if !name.is_empty() {
                        set_text(
                            &mut sheet,
                            TIMESHEET_COL_COMMENT_START_INDEX,
                            row,
                            name,
                        );
                    }
                }
            } else {
                set_number(
                    &mut sheet,
                    TIMESHEET_COL_MAIN_INDEX,
                    row,
                    day_data.main_work_hours,
                );
                set_number(
                    &mut sheet,
                    TIMESHEET_COL_SUPPORT_INDEX,
                    row,
                    day_data.support_hours,
                );
                set_number(
                    &mut sheet,
                    TIMESHEET_COL_OT_INDEX,
                    row,
                    day_data.overtime_hours,
                );
                set_number(
                    &mut sheet,
                    TIMESHEET_COL_WAITING_INDEX,
                    row,
                    day_data.waiting_hours,
                );
                set_formula(
                    &mut sheet,
                    TIMESHEET_COL_WORK_INDEX,
                    row,
                    &timesheet_day_work_formula(row),
                );
                set_formula(
                    &mut sheet,
                    TIMESHEET_COL_TOTAL_RECORDED_INDEX,
                    row,
                    &timesheet_day_total_recorded_formula(row),
                );

                let comment = day_data
                    .comments
                    .iter()
                    .filter(|comment| !comment.trim().is_empty())
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("\n");
                if !comment.is_empty() {
                    set_text(
                        &mut sheet,
                        TIMESHEET_COL_COMMENT_START_INDEX,
                        row,
                        &comment,
                    );
                }
            }

            let comment_merge = TIMESHEET_DAY_COMMENT_MERGE
                .replace("{r}", &row.to_string());
            safe_merge(&mut sheet, &comment_merge);
        }

        if week_day_count > 1 {
            safe_merge(
                &mut sheet,
                &format!(
                    "{c}{start}:{c}{end}",
                    c = TIMESHEET_COL_MEMBER,
                    start = week_start_row,
                    end = week_end_row
                ),
            );
        }
        day_offset += week_day_count as usize;
    }

    let total_row = timesheet_total_row(day_offset as u32);
    apply_row_styles(
        &mut sheet,
        total_row,
        &total_styles,
        total_height,
        total_custom_height,
    );
    let total_label_merge = TIMESHEET_TOTAL_LABEL_MERGE.replace("{t}", &total_row.to_string());
    safe_merge(&mut sheet, &total_label_merge);
    set_text(
        &mut sheet,
        TIMESHEET_COL_NO_INDEX,
        total_row,
        TIMESHEET_TOTAL_LABEL,
    );
    for (column_letter, formula) in timesheet_total_sum_formulas(total_row) {
        if day_offset == 0 {
            set_number(&mut sheet, column_index(column_letter), total_row, 0.0);
        } else {
            set_formula(
                &mut sheet,
                column_index(column_letter),
                total_row,
                &formula,
            );
        }
    }
    let total_comment_merge =
        TIMESHEET_TOTAL_COMMENT_MERGE.replace("{t}", &total_row.to_string());
    safe_merge(&mut sheet, &total_comment_merge);

    // Unused helper import guard: clone_row_style remains part of the public
    // utils API and is exercised by workbook_utils tests.
    let _ = clone_row_style;

    workbook
        .add_sheet(sheet)
        .map_err(|err| {
            AppError::new(
                AppErrorCode::SheetNameInvalid,
                format!("Không thể thêm sheet '{}': {err}", summary.sheet_name),
            )
        })?;
    Ok(())
}
