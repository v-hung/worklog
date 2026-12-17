import { act, renderHook, waitFor } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { APP_ERROR_MESSAGES } from '@/constants/ui';
import type {
  AppDefaults,
  ExportResult,
  ReportCalendar,
} from '@/models/generated/bindings';

const ipcMocks = vi.hoisted(() => ({
  getAppDefaults: vi.fn(),
  previewReportCalendar: vi.fn(),
  exportExcelReport: vi.fn(),
  saveHolidayConfig: vi.fn(),
}));

vi.mock('@/services/ipc', () => ipcMocks);

import {
  daysInMonth,
  isValidIsoDate,
  useReportConfig,
  validateReportConfig,
} from '@/hooks/useReportConfig';

const defaults: AppDefaults = {
  templatePath: 'C:/templates/template.xlsx',
  defaultOutputDir: 'C:/output',
  exportDate: '2026-12-17',
  standardDailyHours: 8,
  holidays: ['2026-12-16'],
  defaultMappingsCount: 2,
};

const calendar: ReportCalendar = {
  periodStart: '2026-12-14',
  periodEnd: '2026-12-18',
  workingDays: 4,
  holidayDays: 1,
  weeks: [
    {
      index: 1,
      start: '2026-12-14',
      end: '2026-12-20',
      days: [
        {
          date: '2026-12-14',
          dayType: 'WORKDAY',
          weekdayLabel: '月',
          weekLabel: 'Week1 (月 12/14)',
          isHoliday: false,
        },
        {
          date: '2026-12-16',
          dayType: 'HOLIDAY',
          weekdayLabel: '水',
          weekLabel: 'Week1 (水 12/16)',
          isHoliday: true,
        },
      ],
    },
  ],
};

const exportResult: ExportResult = {
  outputPath: 'C:/output/実績稼働時間管理表_製造第二課-20261217(1).xlsx',
  fileName: '実績稼働時間管理表_製造第二課-20261217(1).xlsx',
  sheetNames: ['実績稼働時間', '集計_Dashboard', 'TimeSheet_HungNV'],
  employeesExported: 1,
  recalculatedCells: 12,
  warnings: [
    {
      fileName: 'Trần Văn B',
      line: 0,
      field: 'fullName',
      code: 'UNMAPPED_EMPLOYEE',
      message: 'Nhân sự chưa có trong danh sách ánh xạ; đã dùng tên tạm.',
    },
  ],
};

describe('hooks/useReportConfig', () => {
  beforeEach(() => {
    ipcMocks.getAppDefaults.mockReset();
    ipcMocks.previewReportCalendar.mockReset();
    ipcMocks.exportExcelReport.mockReset();
    ipcMocks.saveHolidayConfig.mockReset();
  });

  it('loads defaults and builds the initial month period config', async () => {
    ipcMocks.getAppDefaults.mockResolvedValue(defaults);
    const { result } = renderHook(() => useReportConfig());

    await act(async () => {
      await result.current.loadDefaults();
    });

    expect(result.current.defaults).toEqual(defaults);
    expect(result.current.config).toEqual({
      year: 2026,
      month: 12,
      periodStart: '2026-12-01',
      periodEnd: '2026-12-31',
      standardDays: 31,
      standardDailyHours: 8,
      holidays: ['2026-12-16'],
      outputDir: 'C:/output',
      templatePath: 'C:/templates/template.xlsx',
      exportDate: '2026-12-17',
    });
    expect(result.current.loading).toBe(false);
    expect(result.current.error).toBeNull();
  });

  it('updates default period when the month changes and handles leap years', async () => {
    ipcMocks.getAppDefaults.mockResolvedValue(defaults);
    const { result } = renderHook(() => useReportConfig());
    await act(async () => {
      await result.current.loadDefaults();
    });

    act(() => result.current.changeMonth(2026, 2));
    expect(result.current.config?.periodStart).toBe('2026-02-01');
    expect(result.current.config?.periodEnd).toBe('2026-02-28');
    expect(result.current.config?.standardDays).toBe(28);

    act(() => result.current.changeMonth(2024, 2));
    expect(result.current.config?.periodEnd).toBe('2024-02-29');

    expect(daysInMonth(2026, 12)).toBe(31);
    expect(daysInMonth(2026, 13)).toBe(0);
    expect(isValidIsoDate('2026-02-29')).toBe(false);
    expect(isValidIsoDate('2024-02-29')).toBe(true);
  });

  it('allows overriding period, standard days, standard hours and holidays', async () => {
    ipcMocks.getAppDefaults.mockResolvedValue(defaults);
    const { result } = renderHook(() => useReportConfig());
    await act(async () => {
      await result.current.loadDefaults();
    });

    act(() => {
      result.current.updateConfig({
        periodStart: '2026-12-14',
        periodEnd: '2026-12-18',
        standardDays: 5,
        standardDailyHours: 7.5,
        outputDir: 'D:/reports',
      });
      result.current.setHolidays(['2026-12-16', '2026-12-15']);
    });

    expect(result.current.config).toMatchObject({
      periodStart: '2026-12-14',
      periodEnd: '2026-12-18',
      standardDays: 5,
      standardDailyHours: 7.5,
      outputDir: 'D:/reports',
      holidays: ['2026-12-16', '2026-12-15'],
    });
  });

  it('validates config before preview/export and reports invalid config errors', async () => {
    ipcMocks.getAppDefaults.mockResolvedValue(defaults);
    const { result } = renderHook(() => useReportConfig());
    await act(async () => {
      await result.current.loadDefaults();
    });

    act(() => {
      result.current.updateConfig({
        periodStart: '2026-12-20',
        periodEnd: '2026-12-14',
      });
    });

    await act(async () => {
      await result.current.previewCalendar();
    });
    expect(ipcMocks.previewReportCalendar).not.toHaveBeenCalled();
    expect(result.current.error).toBe(
      APP_ERROR_MESSAGES.INVALID_REPORT_CONFIG,
    );

    await act(async () => {
      await result.current.exportReport();
    });
    expect(ipcMocks.exportExcelReport).not.toHaveBeenCalled();

    const errors = validateReportConfig(
      {
        year: 2026,
        month: 12,
        periodStart: '2026-12-20',
        periodEnd: '2026-12-14',
        standardDays: 0,
        standardDailyHours: 0,
        holidays: ['bad-date'],
        outputDir: '',
        templatePath: null,
        exportDate: '2026-12-17',
      },
      true,
    );
    expect(errors.length).toBeGreaterThan(3);
  });

  it('calls preview_report_calendar with the current config', async () => {
    ipcMocks.getAppDefaults.mockResolvedValue(defaults);
    ipcMocks.previewReportCalendar.mockResolvedValue(calendar);
    const { result } = renderHook(() => useReportConfig());
    await act(async () => {
      await result.current.loadDefaults();
    });
    act(() => {
      result.current.updateConfig({
        periodStart: '2026-12-14',
        periodEnd: '2026-12-18',
        standardDays: 5,
      });
    });

    await act(async () => {
      await result.current.previewCalendar();
    });

    expect(ipcMocks.previewReportCalendar).toHaveBeenCalledWith(
      expect.objectContaining({
        periodStart: '2026-12-14',
        periodEnd: '2026-12-18',
        standardDays: 5,
      }),
    );
    expect(result.current.calendar).toEqual(calendar);
    expect(result.current.previewing).toBe(false);
    expect(result.current.error).toBeNull();
  });

  it('exports the report, stores the result and preserves state on failure', async () => {
    ipcMocks.getAppDefaults.mockResolvedValue(defaults);
    ipcMocks.previewReportCalendar.mockResolvedValue(calendar);
    ipcMocks.exportExcelReport.mockResolvedValueOnce(exportResult);
    const { result } = renderHook(() => useReportConfig());
    await act(async () => {
      await result.current.loadDefaults();
    });
    act(() => {
      result.current.updateConfig({
        periodStart: '2026-12-14',
        periodEnd: '2026-12-18',
        standardDays: 5,
      });
    });
    await act(async () => {
      await result.current.previewCalendar();
    });

    await act(async () => {
      await result.current.exportReport();
    });
    expect(result.current.result).toEqual(exportResult);
    expect(result.current.exporting).toBe(false);
    expect(result.current.error).toBeNull();

    const configBefore = result.current.config;
    const calendarBefore = result.current.calendar;
    ipcMocks.exportExcelReport.mockRejectedValueOnce({
      code: 'TEMPLATE_NOT_FOUND',
      message: 'backend raw',
    });
    await act(async () => {
      await result.current.exportReport();
    });
    await waitFor(() => {
      expect(result.current.exporting).toBe(false);
    });
    expect(result.current.error).toBe(APP_ERROR_MESSAGES.TEMPLATE_NOT_FOUND);
    expect(result.current.config).toEqual(configBefore);
    expect(result.current.calendar).toEqual(calendarBefore);
    expect(result.current.result).toEqual(exportResult);
  });

  it('saves holidays through save_holiday_config and updates state from backend', async () => {
    ipcMocks.getAppDefaults.mockResolvedValue(defaults);
    ipcMocks.saveHolidayConfig.mockResolvedValue({
      holidays: ['2026-12-15', '2026-12-16'],
    });
    const { result } = renderHook(() => useReportConfig());
    await act(async () => {
      await result.current.loadDefaults();
    });
    act(() => {
      result.current.setHolidays(['2026-12-16', '2026-12-15']);
    });

    await act(async () => {
      await result.current.saveHolidays();
    });
    expect(ipcMocks.saveHolidayConfig).toHaveBeenCalledWith({
      holidays: ['2026-12-16', '2026-12-15'],
    });
    expect(result.current.config?.holidays).toEqual([
      '2026-12-15',
      '2026-12-16',
    ]);
  });
});
