import { beforeEach, describe, expect, it, vi } from 'vitest';
import type {
  DailyUserSummary,
  EmployeeMapping,
  FileEntry,
  Holiday,
  RowWarning,
} from '@/models/generated/bindings';

const { invokeMock } = vi.hoisted(() => ({
  invokeMock: vi.fn(),
}));

vi.mock('@tauri-apps/api/core', () => ({
  invoke: invokeMock,
}));

import {
  addHoliday,
  clearTimelogFiles,
  deleteHoliday,
  exportEmployeeMappingsCsv,
  exportExcelReport,
  exportHolidaysCsv,
  getAppDefaults,
  getHolidayConfig,
  getTimelogSession,
  importEmployeeMappingsCsv,
  importHolidaysCsv,
  importTimelogFiles,
  listEmployeeMappings,
  listHolidays,
  previewReportCalendar,
  removeTimelogFile,
  removeTimelogUser,
  saveEmployeeMappings,
  saveHolidayConfig,
  saveHolidays,
  updateHoliday,
} from '@/services/ipc';

type TimelogSessionView = {
  files: FileEntry[];
  warnings: RowWarning[];
  summaries: DailyUserSummary[];
};

type HolidayConfigV2 = {
  version: 2;
  holidays: Holiday[];
};

const sessionView: TimelogSessionView = {
  files: [
    {
      id: 'file-1',
      fileName: 'timelog_multi_users.csv',
      path: 'C:/tmp/timelog_multi_users.csv',
      loadedOrder: 0,
      rowCount: 2,
      validRowCount: 1,
      warningCount: 1,
      status: 'WITH_WARNINGS',
    },
  ],
  warnings: [
    {
      fileId: 'file-1',
      fileName: 'timelog_multi_users.csv',
      line: 3,
      field: 'Hours',
      code: 'CSV_INVALID_HOURS',
      message: 'Giá trị giờ trong dòng không hợp lệ.',
    },
  ],
  summaries: [
    {
      user: 'Trần Văn A',
      date: '2026-12-17',
      mainWorkHours: 6.5,
      supportHours: 1.5,
      waitingHours: 0,
      overtimeHours: 0,
      totalHours: 8,
      comments: ['Phát triển API', 'Hỗ trợ review'],
    },
  ],
};

const mapping: EmployeeMapping = {
  shortName: 'HungNV',
  fullName: 'Nguyen Viet Hung',
  role: 'SE',
};

const holiday: Holiday = { date: '2026-11-03', name: '文化の日' };

const holidayConfig: HolidayConfigV2 = {
  version: 2,
  holidays: [holiday],
};

const csvResult = {
  path: 'C:/out/employee_mappings(1).csv',
  fileName: 'employee_mappings(1).csv',
};

describe('services/ipc timelog wrappers', () => {
  beforeEach(() => {
    invokeMock.mockReset();
  });

  it('invokes import_timelog_files with the paths argument and returns the session view', async () => {
    invokeMock.mockResolvedValue(sessionView);

    const result = await importTimelogFiles(['C:/tmp/a.csv', 'C:/tmp/b.csv']);

    expect(invokeMock).toHaveBeenCalledTimes(1);
    expect(invokeMock).toHaveBeenCalledWith('import_timelog_files', {
      paths: ['C:/tmp/a.csv', 'C:/tmp/b.csv'],
    });
    expect(result).toEqual(sessionView);
  });

  it('invokes remove_timelog_file with fileId and returns the updated session view', async () => {
    const nextView: TimelogSessionView = {
      files: [],
      warnings: [],
      summaries: [],
    };
    invokeMock.mockResolvedValue(nextView);

    const result = await removeTimelogFile('file-1');

    expect(invokeMock).toHaveBeenCalledTimes(1);
    expect(invokeMock).toHaveBeenCalledWith('remove_timelog_file', {
      fileId: 'file-1',
    });
    expect(result).toEqual(nextView);
  });

  it('invokes clear_timelog_files without arguments', async () => {
    const emptyView: TimelogSessionView = {
      files: [],
      warnings: [],
      summaries: [],
    };
    invokeMock.mockResolvedValue(emptyView);

    const result = await clearTimelogFiles();

    expect(invokeMock).toHaveBeenCalledTimes(1);
    expect(invokeMock).toHaveBeenCalledWith('clear_timelog_files');
    expect(result).toEqual(emptyView);
  });

  it('invokes get_timelog_session without arguments', async () => {
    invokeMock.mockResolvedValue(sessionView);

    const result = await getTimelogSession();

    expect(invokeMock).toHaveBeenCalledTimes(1);
    expect(invokeMock).toHaveBeenCalledWith('get_timelog_session');
    expect(result).toEqual(sessionView);
  });

  it('invokes remove_timelog_user with user and returns the updated session view', async () => {
    const filteredView: TimelogSessionView = {
      files: sessionView.files,
      warnings: sessionView.warnings,
      summaries: [],
    };
    invokeMock.mockResolvedValue(filteredView);

    const result = await removeTimelogUser('Trần Văn A');

    expect(invokeMock).toHaveBeenCalledTimes(1);
    expect(invokeMock).toHaveBeenCalledWith('remove_timelog_user', {
      user: 'Trần Văn A',
    });
    expect(result).toEqual(filteredView);
  });

  it('propagates AppError rejections from invoke', async () => {
    const error = {
      code: 'FILE_NOT_FOUND',
      message: 'Không tìm thấy tệp trong phiên làm việc hiện tại.',
    };
    invokeMock.mockRejectedValue(error);

    await expect(removeTimelogFile('missing')).rejects.toEqual(error);
  });
});

describe('services/ipc employee and report wrappers', () => {
  beforeEach(() => {
    invokeMock.mockReset();
  });

  it('invokes employee mapping commands with the expected arguments', async () => {
    invokeMock.mockResolvedValueOnce([mapping]);
    await expect(listEmployeeMappings()).resolves.toEqual([mapping]);
    expect(invokeMock).toHaveBeenCalledWith('list_employee_mappings');

    invokeMock.mockResolvedValueOnce([mapping]);
    await expect(saveEmployeeMappings([mapping])).resolves.toEqual([mapping]);
    expect(invokeMock).toHaveBeenCalledWith('save_employee_mappings', {
      mappings: [mapping],
    });
  });

  it('invokes employee mapping CSV import/export wrappers with path arguments', async () => {
    invokeMock.mockResolvedValueOnce([mapping]);
    await expect(
      importEmployeeMappingsCsv('C:/in/employee_mappings.csv'),
    ).resolves.toEqual([mapping]);
    expect(invokeMock).toHaveBeenCalledWith('import_employee_mappings_csv', {
      path: 'C:/in/employee_mappings.csv',
    });

    invokeMock.mockResolvedValueOnce(csvResult);
    await expect(
      exportEmployeeMappingsCsv('C:/out/employee_mappings.csv', [mapping]),
    ).resolves.toEqual(csvResult);
    expect(invokeMock).toHaveBeenCalledWith('export_employee_mappings_csv', {
      path: 'C:/out/employee_mappings.csv',
      mappings: [mapping],
    });
  });

  it('invokes report config, holiday, calendar and export commands', async () => {
    invokeMock.mockResolvedValueOnce({});
    await getAppDefaults();
    expect(invokeMock).toHaveBeenCalledWith('get_app_defaults');

    invokeMock.mockResolvedValueOnce(holidayConfig);
    await getHolidayConfig();
    expect(invokeMock).toHaveBeenCalledWith('get_holiday_config');

    invokeMock.mockResolvedValueOnce(holidayConfig);
    await saveHolidayConfig(holidayConfig);
    expect(invokeMock).toHaveBeenCalledWith('save_holiday_config', {
      config: holidayConfig,
    });

    const config = {
      year: 2026,
      month: 12,
      periodStart: '2026-12-01',
      periodEnd: '2026-12-31',
      standardDailyHours: 8,
      holidays: ['2026-12-16'],
      outputDir: 'C:/out',
      templatePath: null,
    };
    invokeMock.mockResolvedValueOnce({
      periodStart: '2026-12-01',
      periodEnd: '2026-12-31',
      weeks: [],
      workingDays: 0,
      holidayDays: 0,
    });
    await previewReportCalendar(config);
    expect(invokeMock).toHaveBeenCalledWith('preview_report_calendar', {
      config,
    });

    const result = {
      outputPath: 'C:/out/report.xlsx',
      fileName: 'report.xlsx',
      sheetNames: ['実績稼働時間'],
      employeesExported: 1,
      recalculatedCells: 1,
      warnings: [],
    };
    invokeMock.mockResolvedValueOnce(result);
    await expect(exportExcelReport(config)).resolves.toEqual(result);
    expect(invokeMock).toHaveBeenCalledWith('export_excel_report', {
      config,
    });
  });
});

describe('services/ipc holiday settings wrappers', () => {
  beforeEach(() => {
    invokeMock.mockReset();
  });

  it('invokes list_holidays and save_holidays with v2 config', async () => {
    invokeMock.mockResolvedValueOnce(holidayConfig);
    await expect(listHolidays()).resolves.toEqual(holidayConfig);
    expect(invokeMock).toHaveBeenCalledWith('list_holidays');

    invokeMock.mockResolvedValueOnce(holidayConfig);
    await expect(saveHolidays(holidayConfig)).resolves.toEqual(holidayConfig);
    expect(invokeMock).toHaveBeenCalledWith('save_holidays', {
      config: holidayConfig,
    });
  });

  it('invokes holiday CRUD commands with the expected arguments', async () => {
    invokeMock.mockResolvedValueOnce(holidayConfig);
    await expect(addHoliday(holiday)).resolves.toEqual(holidayConfig);
    expect(invokeMock).toHaveBeenCalledWith('add_holiday', { holiday });

    const updated: Holiday = { date: '2026-11-04', name: 'Ngày mới' };
    invokeMock.mockResolvedValueOnce({
      version: 2,
      holidays: [updated],
    });
    await expect(
      updateHoliday('2026-11-03', updated),
    ).resolves.toEqual({ version: 2, holidays: [updated] });
    expect(invokeMock).toHaveBeenCalledWith('update_holiday', {
      originalDate: '2026-11-03',
      holiday: updated,
    });

    invokeMock.mockResolvedValueOnce({ version: 2, holidays: [] });
    await expect(deleteHoliday('2026-11-03')).resolves.toEqual({
      version: 2,
      holidays: [],
    });
    expect(invokeMock).toHaveBeenCalledWith('delete_holiday', {
      date: '2026-11-03',
    });
  });

  it('invokes holiday CSV import/export wrappers with path arguments', async () => {
    invokeMock.mockResolvedValueOnce(holidayConfig);
    await expect(importHolidaysCsv('C:/in/holidays.csv')).resolves.toEqual(
      holidayConfig,
    );
    expect(invokeMock).toHaveBeenCalledWith('import_holidays_csv', {
      path: 'C:/in/holidays.csv',
    });

    const holidayCsvResult = {
      path: 'C:/out/holidays(1).csv',
      fileName: 'holidays(1).csv',
    };
    invokeMock.mockResolvedValueOnce(holidayCsvResult);
    await expect(
      exportHolidaysCsv('C:/out/holidays.csv', [holiday]),
    ).resolves.toEqual(holidayCsvResult);
    expect(invokeMock).toHaveBeenCalledWith('export_holidays_csv', {
      path: 'C:/out/holidays.csv',
      holidays: [holiday],
    });
  });
});
