import { invoke } from '@tauri-apps/api/core';
import type {
  AppDefaults,
  CsvExportResult,
  EmployeeMapping,
  ExportResult,
  Holiday,
  HolidayConfig,
  MonthlyReportConfig_Deserialize,
  ReportCalendar,
  TimelogSessionView,
} from '@/models/generated/bindings';

/**
 * Adapter IPC duy nhất giữa frontend và Tauri backend.
 * Các wrapper command có kiểu theo hợp đồng `contracts/tauri-commands.md`.
 */
export function importTimelogFiles(paths: string[]): Promise<TimelogSessionView> {
  return invoke<TimelogSessionView>('import_timelog_files', { paths });
}

export function removeTimelogFile(fileId: string): Promise<TimelogSessionView> {
  return invoke<TimelogSessionView>('remove_timelog_file', { fileId });
}

export function removeTimelogUser(user: string): Promise<TimelogSessionView> {
  return invoke<TimelogSessionView>('remove_timelog_user', { user });
}

export function clearTimelogFiles(): Promise<TimelogSessionView> {
  return invoke<TimelogSessionView>('clear_timelog_files');
}

export function getTimelogSession(): Promise<TimelogSessionView> {
  return invoke<TimelogSessionView>('get_timelog_session');
}

export function listEmployeeMappings(): Promise<EmployeeMapping[]> {
  return invoke<EmployeeMapping[]>('list_employee_mappings');
}

export function saveEmployeeMappings(
  mappings: EmployeeMapping[],
): Promise<EmployeeMapping[]> {
  return invoke<EmployeeMapping[]>('save_employee_mappings', { mappings });
}

export function importEmployeeMappingsCsv(
  path: string,
): Promise<EmployeeMapping[]> {
  return invoke<EmployeeMapping[]>('import_employee_mappings_csv', { path });
}

export function exportEmployeeMappingsCsv(
  path: string,
  mappings: EmployeeMapping[],
): Promise<CsvExportResult> {
  return invoke<CsvExportResult>('export_employee_mappings_csv', {
    path,
    mappings,
  });
}

export function getAppDefaults(): Promise<AppDefaults> {
  return invoke<AppDefaults>('get_app_defaults');
}

export function getHolidayConfig(): Promise<HolidayConfig> {
  return invoke<HolidayConfig>('get_holiday_config');
}

export function saveHolidayConfig(
  config: HolidayConfig,
): Promise<HolidayConfig> {
  return invoke<HolidayConfig>('save_holiday_config', { config });
}

export function listHolidays(): Promise<HolidayConfig> {
  return invoke<HolidayConfig>('list_holidays');
}

export function saveHolidays(config: HolidayConfig): Promise<HolidayConfig> {
  return invoke<HolidayConfig>('save_holidays', { config });
}

export function addHoliday(holiday: Holiday): Promise<HolidayConfig> {
  return invoke<HolidayConfig>('add_holiday', { holiday });
}

export function updateHoliday(
  originalDate: string,
  holiday: Holiday,
): Promise<HolidayConfig> {
  return invoke<HolidayConfig>('update_holiday', { originalDate, holiday });
}

export function deleteHoliday(date: string): Promise<HolidayConfig> {
  return invoke<HolidayConfig>('delete_holiday', { date });
}

export function importHolidaysCsv(path: string): Promise<HolidayConfig> {
  return invoke<HolidayConfig>('import_holidays_csv', { path });
}

export function exportHolidaysCsv(
  path: string,
  holidays: Holiday[],
): Promise<CsvExportResult> {
  return invoke<CsvExportResult>('export_holidays_csv', { path, holidays });
}

export function previewReportCalendar(
  config: MonthlyReportConfig_Deserialize,
): Promise<ReportCalendar> {
  return invoke<ReportCalendar>('preview_report_calendar', { config });
}

export function exportExcelReport(
  config: MonthlyReportConfig_Deserialize,
): Promise<ExportResult> {
  return invoke<ExportResult>('export_excel_report', { config });
}

export function openExportedFile(path: string): Promise<void> {
  return invoke<void>('open_exported_file', { path });
}
