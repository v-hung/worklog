//! Excel report export orchestrator.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::Path;

use chrono::NaiveDate;

use crate::constants::excel_layout::dashboard::dashboard_member_last_row;
use crate::constants::export::{output_file_name, NO_EMPLOYEES_IN_SESSION_MESSAGE};
use crate::constants::sheets::{SHEET_DASHBOARD, SHEET_SUMMARY, SHEET_TIMESHEET_TEMPLATE};
use crate::error::{AppError, AppErrorCode};
use crate::excel::dashboard_writer::write_dashboard;
use crate::excel::formula_normalizer::normalize_workbook;
use crate::excel::recalculator::recalculate_workbook;
use crate::excel::summary_writer::write_summary;
use crate::excel::template_validator::load_and_validate_template;
use crate::excel::timesheet_writer::write_timesheet;
use crate::excel::xml_bridge::finalize_package;
use crate::models::employee::EmployeeMapping;
use crate::models::export::ExportResult;
use crate::models::report::{EmployeePeriodSummary, MonthlyReportConfig};
use crate::models::timelog::DailyUserSummary;
use crate::services::calendar::{
    build_calendar, build_employee_period_data, validate_report_config,
};
use crate::services::employee_resolver::{resolve_employee, sheet_name_for};
use crate::services::output_naming::publish_unique_file;

fn validate_output_dir(output_dir: &str) -> Result<std::path::PathBuf, AppError> {
    let trimmed = output_dir.trim();
    if trimmed.is_empty() {
        return Err(AppError::new(
            AppErrorCode::OutputDirNotWritable,
            "Thư mục đích không được để trống.",
        ));
    }
    let path = std::path::PathBuf::from(trimmed);
    if !path.is_dir() {
        return Err(AppError::new(
            AppErrorCode::OutputDirNotWritable,
            format!("Thư mục đích không tồn tại: {}", path.display()),
        ));
    }
    let probe = tempfile::Builder::new()
        .prefix(".worklog-write-probe-")
        .tempfile_in(&path)
        .map_err(|err| {
            AppError::new(
                AppErrorCode::OutputDirNotWritable,
                format!(
                    "Không thể ghi vào thư mục đích {}: {err}",
                    path.display()
                ),
            )
        })?;
    drop(probe);
    Ok(path)
}

fn absolute_display_path(path: &Path) -> String {
    if path.is_absolute() {
        path.to_string_lossy().into_owned()
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(path))
            .unwrap_or_else(|_| path.to_path_buf())
            .to_string_lossy()
            .into_owned()
    }
}

/// Build all period summaries in deterministic user order.
///
/// Every user present in the session is exported, even when they have no
/// timelog rows inside the selected period; their days are then zero-filled.
fn build_employee_summaries(
    config: &MonthlyReportConfig,
    calendar: &crate::models::report::ReportCalendar,
    summaries: &[DailyUserSummary],
    mappings: &[EmployeeMapping],
) -> Result<(Vec<EmployeePeriodSummary>, Vec<crate::models::file::RowWarning>), AppError> {
    let mut grouped: BTreeMap<String, HashMap<NaiveDate, &DailyUserSummary>> = BTreeMap::new();
    for summary in summaries {
        let by_date = grouped.entry(summary.user.clone()).or_default();
        if summary.date >= config.period_start && summary.date <= config.period_end {
            by_date.insert(summary.date, summary);
        }
    }

    if grouped.is_empty() {
        return Err(AppError::new(
            AppErrorCode::NoEmployeesInPeriod,
            NO_EMPLOYEES_IN_SESSION_MESSAGE,
        ));
    }

    let mut used_short_names = std::collections::HashSet::new();
    let mut warnings = Vec::new();
    let mut employees = Vec::new();

    for (user, by_date) in grouped {
        let resolved = resolve_employee(&user, mappings, &mut used_short_names);
        warnings.extend(resolved.warnings.clone());
        let data = build_employee_period_data(
            calendar,
            &by_date,
            config.standard_daily_hours,
        );
        let sheet_name = sheet_name_for(&resolved.mapping);
        let total_row = crate::constants::excel_layout::timesheet::timesheet_total_row(
            data.days.len() as u32,
        );
        employees.push(EmployeePeriodSummary {
            mapping: resolved.mapping,
            is_unmapped: resolved.is_unmapped,
            sheet_name,
            days: data.days,
            leave_hours: data.leave_hours,
            totals: data.totals,
            total_row,
        });
    }

    Ok((employees, warnings))
}

/// Export the Excel report and publish it with a unique, non-overwriting name.
pub fn export_report(
    config: &MonthlyReportConfig,
    summaries: &[DailyUserSummary],
    mappings: &[EmployeeMapping],
    template_path: &Path,
) -> Result<ExportResult, AppError> {
    export_report_with_holiday_names(
        config,
        summaries,
        mappings,
        template_path,
        &HashMap::new(),
    )
}

/// Export the Excel report, writing `holiday_names` into the merged comment
/// cell (`J:L`) of holiday rows on every `TimeSheet_<short_name>` sheet.
pub fn export_report_with_holiday_names(
    config: &MonthlyReportConfig,
    summaries: &[DailyUserSummary],
    mappings: &[EmployeeMapping],
    template_path: &Path,
    holiday_names: &HashMap<NaiveDate, String>,
) -> Result<ExportResult, AppError> {
    validate_report_config(config)?;

    let template_bytes = fs::read(template_path).map_err(|err| {
        if template_path.exists() {
            AppError::new(
                AppErrorCode::TemplateInvalid,
                format!(
                    "Không thể đọc tệp mẫu Excel {}: {err}",
                    template_path.display()
                ),
            )
        } else {
            AppError::new(
                AppErrorCode::TemplateNotFound,
                format!("Không tìm thấy tệp mẫu Excel: {}", template_path.display()),
            )
        }
    })?;
    let mut workbook = load_and_validate_template(template_path)?;
    let output_dir = validate_output_dir(&config.output_dir)?;

    let calendar = build_calendar(config)?;
    let (employees, warnings) =
        build_employee_summaries(config, &calendar, summaries, mappings)?;

    for employee in &employees {
        write_timesheet(&mut workbook, employee, &calendar, holiday_names)?;
    }
    write_summary(&mut workbook, config, &employees, &calendar)?;
    write_dashboard(&mut workbook, employees.len() as u32)?;

    if workbook.sheet_by_name(SHEET_TIMESHEET_TEMPLATE).is_ok() {
        workbook
            .remove_sheet_by_name(SHEET_TIMESHEET_TEMPLATE)
            .map_err(|err| {
                AppError::new(
                    AppErrorCode::InternalError,
                    format!(
                        "Không thể xóa sheet mẫu {SHEET_TIMESHEET_TEMPLATE}: {err}"
                    ),
                )
            })?;
    }

    let sheet_names: Vec<String> = workbook
        .sheet_collection()
        .iter()
        .map(|sheet| sheet.name().to_string())
        .collect();
    debug_assert!(sheet_names.first().map(String::as_str) == Some(SHEET_SUMMARY));
    debug_assert!(sheet_names.get(1).map(String::as_str) == Some(SHEET_DASHBOARD));

    // Normalize any legacy fixed total ranges on the in-memory copy before
    // recalculation; the template file on disk is never modified.
    normalize_workbook(&mut workbook);

    let recalc = recalculate_workbook(&workbook)?;

    let mut generated_bytes = Vec::new();
    umya_spreadsheet::writer::xlsx::write_writer(&workbook, &mut generated_bytes).map_err(
        |err| {
            AppError::new(
                AppErrorCode::OutputWriteFailed,
                format!("Không thể tạo nội dung tệp Excel: {err}"),
            )
        },
    )?;

    let last_member_row = dashboard_member_last_row(employees.len() as u32);
    let final_bytes = finalize_package(
        &generated_bytes,
        &template_bytes,
        &recalc.values,
        last_member_row,
    )?;

    let base_file_name = output_file_name(config.period_start, config.period_end);
    let published = publish_unique_file(&output_dir, &base_file_name, &final_bytes)?;

    Ok(ExportResult {
        output_path: absolute_display_path(&published.path),
        file_name: published.file_name,
        sheet_names,
        employees_exported: employees.len() as u32,
        recalculated_cells: recalc.recalculated_cells,
        warnings,
    })
}
