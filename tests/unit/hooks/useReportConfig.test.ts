import { act, renderHook, waitFor } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { APP_ERROR_MESSAGES } from '@/constants/ui';
import type {
  AppDefaults,
  ExportResult,
  ReportCalendar,
} from '@/models/generated/bindings';

const sessionState = vi.hoisted(() => ({
  dateRange: {
    start: '2026-12-14',
    end: '2026-12-18',
  },
  selectedUser: 'Trần Văn A' as string | null,
}));

const ipcMocks = vi.hoisted(() => ({
  getAppDefaults: vi.fn(),
  getHolidayConfig: vi.fn(),
  listHolidays: vi.fn(),
  saveHolidayConfig: vi.fn(),
  previewReportCalendar: vi.fn(),
  exportExcelReport: vi.fn(),
}));

vi.mock('@/context/TimelogSessionContext', () => ({
  useTimelogSession: () => sessionState,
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
  // Stale defaults holidays must be ignored in favor of listHolidays.
  holidays: ['2026-01-01'],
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
  outputPath: 'C:/output/実績稼働時間管理表_製造第二課-20261214-20261218(1).xlsx',
  fileName: '実績稼働時間管理表_製造第二課-20261214-20261218(1).xlsx',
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
    sessionState.dateRange = {
      start: '2026-12-14',
      end: '2026-12-18',
    };
    ipcMocks.getAppDefaults.mockReset();
    ipcMocks.getHolidayConfig.mockReset();
    ipcMocks.listHolidays.mockReset();
    ipcMocks.saveHolidayConfig.mockReset();
    ipcMocks.previewReportCalendar.mockReset();
    ipcMocks.exportExcelReport.mockReset();
    ipcMocks.getAppDefaults.mockResolvedValue(defaults);
    ipcMocks.listHolidays.mockResolvedValue({
      version: 2,
      holidays: [
        { date: '2026-12-16', name: 'Ngày lễ 1' },
        { date: '2026-12-17', name: 'Ngày lễ 2' },
      ],
    });
  });

  it('builds the report config from session dateRange, defaults and Settings holidays without legacy fields', async () => {
    const { result } = renderHook(() => useReportConfig());

    await act(async () => {
      await result.current.loadDefaults();
    });

    expect(ipcMocks.getAppDefaults).toHaveBeenCalled();
    expect(ipcMocks.listHolidays).toHaveBeenCalled();
    expect(ipcMocks.getHolidayConfig).not.toHaveBeenCalled();
    expect(result.current.config).toEqual({
      year: 2026,
      month: 12,
      periodStart: '2026-12-14',
      periodEnd: '2026-12-18',
      standardDailyHours: 8,
      holidays: ['2026-12-16', '2026-12-17'],
      outputDir: 'C:/output',
      templatePath: 'C:/templates/template.xlsx',
    });
    expect(result.current.config).not.toHaveProperty('standardDays');
    expect(result.current.config).not.toHaveProperty('exportDate');
    expect(result.current.loading).toBe(false);
    expect(result.current.error).toBeNull();
    expect(result.current).not.toHaveProperty('saveHolidays');
    expect(result.current).not.toHaveProperty('setHolidays');
    expect(ipcMocks.saveHolidayConfig).not.toHaveBeenCalled();
  });

  it('derives year/month and period from the session dateRange rather than defaults.exportDate', async () => {
    sessionState.dateRange = {
      start: '2026-11-02',
      end: '2026-11-06',
    };
    const { result } = renderHook(() => useReportConfig());

    await act(async () => {
      await result.current.loadDefaults();
    });

    expect(result.current.config).toMatchObject({
      year: 2026,
      month: 11,
      periodStart: '2026-11-02',
      periodEnd: '2026-11-06',
    });
    expect(result.current.config).not.toHaveProperty('standardDays');
    expect(result.current.config).not.toHaveProperty('exportDate');
  });

  it('validates the dateRange and other config fields before preview/export', async () => {
    sessionState.dateRange = {
      start: '2026-12-20',
      end: '2026-12-14',
    };
    const { result } = renderHook(() => useReportConfig());
    await act(async () => {
      await result.current.loadDefaults();
    });

    await act(async () => {
      await result.current.previewCalendar();
    });
    expect(ipcMocks.previewReportCalendar).not.toHaveBeenCalled();
    expect(result.current.error).toBe(APP_ERROR_MESSAGES.INVALID_REPORT_CONFIG);

    await act(async () => {
      await result.current.exportReport();
    });
    expect(ipcMocks.exportExcelReport).not.toHaveBeenCalled();
    expect(result.current.error).toBe(APP_ERROR_MESSAGES.INVALID_REPORT_CONFIG);

    const errors = validateReportConfig(
      {
        year: 2026,
        month: 12,
        periodStart: '2026-12-20',
        periodEnd: '2026-12-14',
        standardDailyHours: 0,
        holidays: ['bad-date'],
        outputDir: '',
        templatePath: null,
      },
      true,
    );
    expect(errors.length).toBeGreaterThan(3);
    expect(daysInMonth(2026, 12)).toBe(31);
    expect(daysInMonth(2026, 13)).toBe(0);
    expect(isValidIsoDate('2026-02-29')).toBe(false);
    expect(isValidIsoDate('2024-02-29')).toBe(true);
  });

  it('blocks preview/export for blank or nonexistent dateRange values', async () => {
    sessionState.dateRange = { start: '', end: '' };
    const first = renderHook(() => useReportConfig());
    await act(async () => {
      await first.result.current.loadDefaults();
    });
    await act(async () => {
      await first.result.current.exportReport();
    });
    expect(ipcMocks.exportExcelReport).not.toHaveBeenCalled();
    expect(first.result.current.error).toBe(
      APP_ERROR_MESSAGES.INVALID_REPORT_CONFIG,
    );
    first.unmount();

    sessionState.dateRange = {
      start: '2026-02-30',
      end: '2026-03-02',
    };
    const second = renderHook(() => useReportConfig());
    await act(async () => {
      await second.result.current.loadDefaults();
    });
    await act(async () => {
      await second.result.current.previewCalendar();
    });
    expect(ipcMocks.previewReportCalendar).not.toHaveBeenCalled();
    expect(second.result.current.error).toBe(
      APP_ERROR_MESSAGES.INVALID_REPORT_CONFIG,
    );
  });

  it('calls previewReportCalendar with the current config', async () => {
    ipcMocks.previewReportCalendar.mockResolvedValue(calendar);
    const { result } = renderHook(() => useReportConfig());
    await act(async () => {
      await result.current.loadDefaults();
    });

    await act(async () => {
      await result.current.previewCalendar();
    });

    expect(ipcMocks.previewReportCalendar).toHaveBeenCalledWith(
      expect.objectContaining({
        periodStart: '2026-12-14',
        periodEnd: '2026-12-18',
        holidays: ['2026-12-16', '2026-12-17'],
      }),
    );
    const previewConfig = ipcMocks.previewReportCalendar.mock.calls[0][0];
    expect(previewConfig).not.toHaveProperty('standardDays');
    expect(previewConfig).not.toHaveProperty('exportDate');
    expect(result.current.calendar).toEqual(calendar);
    expect(result.current.previewing).toBe(false);
    expect(result.current.error).toBeNull();
  });

  it('reads current holidays from Settings at export time and preserves state on failure', async () => {
    ipcMocks.exportExcelReport.mockResolvedValueOnce(exportResult);
    const { result } = renderHook(() => useReportConfig());
    await act(async () => {
      await result.current.loadDefaults();
    });

    // Settings changed after the initial load; export must use latest dates.
    ipcMocks.listHolidays.mockClear();
    ipcMocks.listHolidays.mockResolvedValue({
      version: 2,
      holidays: [{ date: '2026-12-15', name: 'Ngày lễ mới nhất' }],
    });

    await act(async () => {
      await result.current.exportReport();
    });

    expect(ipcMocks.listHolidays).toHaveBeenCalled();
    expect(ipcMocks.exportExcelReport).toHaveBeenCalledWith(
      expect.objectContaining({
        year: 2026,
        month: 12,
        periodStart: '2026-12-14',
        periodEnd: '2026-12-18',
        holidays: ['2026-12-15'],
        outputDir: 'C:/output',
      }),
    );
    const exportConfig = ipcMocks.exportExcelReport.mock.calls[0][0];
    expect(exportConfig).not.toHaveProperty('standardDays');
    expect(exportConfig).not.toHaveProperty('exportDate');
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
    expect(ipcMocks.saveHolidayConfig).not.toHaveBeenCalled();
  });
});
