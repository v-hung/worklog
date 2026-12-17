import { invoke } from '@tauri-apps/api/core';
import type {
  AppDefaults,
  EmployeeMapping,
  ExportResult,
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
