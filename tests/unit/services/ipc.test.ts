import { beforeEach, describe, expect, it, vi } from 'vitest';
import type {
  DailyUserSummary,
  FileEntry,
  RowWarning,
} from '@/models/generated/bindings';

const { invokeMock } = vi.hoisted(() => ({
  invokeMock: vi.fn(),
}));

vi.mock('@tauri-apps/api/core', () => ({
  invoke: invokeMock,
}));

import {
  clearTimelogFiles,
  exportExcelReport,
  getAppDefaults,
  getHolidayConfig,
  getTimelogSession,
  importTimelogFiles,
  listEmployeeMappings,
  previewReportCalendar,
  removeTimelogFile,
  saveEmployeeMappings,
  saveHolidayConfig,
} from '@/services/ipc';

type TimelogSessionView = {
  files: FileEntry[];
  warnings: RowWarning[];
  summaries: DailyUserSummary[];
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
    const mappings = [
      { shortName: 'HungNV', fullName: 'Nguyen Viet Hung', role: 'SE' },
    ];
    invokeMock.mockResolvedValueOnce(mappings);
    await expect(listEmployeeMappings()).resolves.toEqual(mappings);
    expect(invokeMock).toHaveBeenCalledWith('list_employee_mappings');

    invokeMock.mockResolvedValueOnce(mappings);
    await expect(saveEmployeeMappings(mappings)).resolves.toEqual(mappings);
    expect(invokeMock).toHaveBeenCalledWith('save_employee_mappings', {
      mappings,
    });
  });

  it('invokes report config, holiday, calendar and export commands', async () => {
    invokeMock.mockResolvedValueOnce({});
    await getAppDefaults();
    expect(invokeMock).toHaveBeenCalledWith('get_app_defaults');

    invokeMock.mockResolvedValueOnce({ holidays: [] });
    await getHolidayConfig();
    expect(invokeMock).toHaveBeenCalledWith('get_holiday_config');

    invokeMock.mockResolvedValueOnce({ holidays: ['2026-12-16'] });
    await saveHolidayConfig({ holidays: ['2026-12-16'] });
    expect(invokeMock).toHaveBeenCalledWith('save_holiday_config', {
      config: { holidays: ['2026-12-16'] },
    });

    const config = {
      year: 2026,
      month: 12,
      periodStart: '2026-12-01',
      periodEnd: '2026-12-31',
      standardDays: 31,
      standardDailyHours: 8,
      holidays: [],
      outputDir: 'C:/out',
      templatePath: null,
      exportDate: '2026-12-17',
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
