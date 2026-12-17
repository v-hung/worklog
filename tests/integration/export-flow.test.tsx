import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type {
  AppDefaults,
  DailyUserSummary,
  ExportResult,
  FileEntry,
  ReportCalendar,
  RowWarning,
} from '@/models/generated/bindings';
import { APP_ERROR_MESSAGES, UI_MESSAGES } from '@/constants/ui';

const mocks = vi.hoisted(() => ({
  ipc: {
    importTimelogFiles: vi.fn(),
    removeTimelogFile: vi.fn(),
    clearTimelogFiles: vi.fn(),
    getTimelogSession: vi.fn(),
    listEmployeeMappings: vi.fn(),
    saveEmployeeMappings: vi.fn(),
    getAppDefaults: vi.fn(),
    getHolidayConfig: vi.fn(),
    saveHolidayConfig: vi.fn(),
    previewReportCalendar: vi.fn(),
    exportExcelReport: vi.fn(),
  },
  openDialog: vi.fn(),
  listen: vi.fn(),
}));

vi.mock('@/services/ipc', () => mocks.ipc);
vi.mock('@tauri-apps/plugin-dialog', () => ({ open: mocks.openDialog }));
vi.mock('@tauri-apps/api/event', () => ({ listen: mocks.listen }));

import App from '@/App';

const fileEntry: FileEntry = {
  id: 'file-1',
  fileName: 'timelog_multi_users.csv',
  path: 'C:/data/timelog_multi_users.csv',
  loadedOrder: 0,
  rowCount: 6,
  validRowCount: 5,
  warningCount: 1,
  status: 'WITH_WARNINGS',
};

const warning: RowWarning = {
  fileId: 'file-1',
  fileName: 'timelog_multi_users.csv',
  line: 3,
  field: 'Hours',
  code: 'CSV_INVALID_HOURS',
  message: 'Giá trị giờ trong dòng không hợp lệ.',
};

const summary: DailyUserSummary = {
  user: 'Trần Văn A',
  date: '2026-12-17',
  mainWorkHours: 6.5,
  supportHours: 1.5,
  waitingHours: 0,
  overtimeHours: 0,
  totalHours: 8,
  comments: ['Phát triển API'],
};

const emptyView = { files: [], warnings: [], summaries: [] };
const viewWithFile = {
  files: [fileEntry],
  warnings: [warning],
  summaries: [summary],
};

const defaults: AppDefaults = {
  templatePath: 'C:/templates/template.xlsx',
  defaultOutputDir: 'C:/output',
  exportDate: '2026-12-17',
  standardDailyHours: 8,
  holidays: [],
  defaultMappingsCount: 1,
};

const calendar: ReportCalendar = {
  periodStart: '2026-12-14',
  periodEnd: '2026-12-18',
  workingDays: 5,
  holidayDays: 0,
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
      ],
    },
  ],
};

const exportResult: ExportResult = {
  outputPath: 'C:/exports/実績稼働時間管理表_製造第二課-20261217(1).xlsx',
  fileName: '実績稼働時間管理表_製造第二課-20261217(1).xlsx',
  sheetNames: ['実績稼働時間', '集計_Dashboard', 'TimeSheet_Trần Văn A'],
  employeesExported: 1,
  recalculatedCells: 14,
  warnings: [
    {
      fileName: 'Trần Văn A',
      line: 0,
      field: 'fullName',
      code: 'UNMAPPED_EMPLOYEE',
      message: 'Nhân sự chưa có trong danh sách ánh xạ; đã dùng tên tạm.',
    },
  ],
};

function resetLocation(hash = '/#/export') {
  window.history.replaceState(null, '', hash);
}

describe('export flow integration', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    resetLocation();
    mocks.openDialog.mockResolvedValue(null);
    mocks.listen.mockResolvedValue(() => {});
    mocks.ipc.getTimelogSession.mockResolvedValue(emptyView);
    mocks.ipc.importTimelogFiles.mockResolvedValue(viewWithFile);
    mocks.ipc.listEmployeeMappings.mockResolvedValue([]);
    mocks.ipc.getAppDefaults.mockResolvedValue(defaults);
    mocks.ipc.previewReportCalendar.mockResolvedValue(calendar);
    mocks.ipc.exportExcelReport.mockResolvedValue(exportResult);
    mocks.ipc.saveHolidayConfig.mockResolvedValue({ holidays: ['2026-12-16'] });
  });

  it('loads defaults, overrides period/holidays, chooses dir, exports and shows warnings', async () => {
    mocks.openDialog.mockImplementation(async (options: { directory?: boolean }) => {
      if (options?.directory) {
        return 'C:/exports';
      }
      return null;
    });

    render(<App />);
    expect(
      await screen.findByRole('heading', {
        name: UI_MESSAGES.exportPageTitle,
      }),
    ).toBeInTheDocument();
    await screen.findByLabelText(UI_MESSAGES.reportYearLabel);

    // Override period and add a holiday.
    const startInput = screen.getByLabelText(
      UI_MESSAGES.reportPeriodStartLabel,
    );
    await userEvent.clear(startInput);
    await userEvent.type(startInput, '2026-12-14');
    const endInput = screen.getByLabelText(UI_MESSAGES.reportPeriodEndLabel);
    await userEvent.clear(endInput);
    await userEvent.type(endInput, '2026-12-18');
    const holidayInput = screen.getByLabelText(UI_MESSAGES.holidayDateLabel);
    await userEvent.type(holidayInput, '2026-12-16');
    await userEvent.click(
      screen.getByRole('button', { name: UI_MESSAGES.addHoliday }),
    );

    await userEvent.click(
      screen.getByRole('button', { name: UI_MESSAGES.previewCalendar }),
    );
    expect(await screen.findByText('Week1 (月 12/14)')).toBeInTheDocument();

    await userEvent.click(
      screen.getByRole('button', { name: UI_MESSAGES.chooseOutputDir }),
    );
    await waitFor(() => {
      expect(
        screen.getByLabelText(UI_MESSAGES.reportOutputDirLabel),
      ).toHaveValue('C:/exports');
    });

    await userEvent.click(
      screen.getByRole('button', { name: UI_MESSAGES.exportReport }),
    );

    await waitFor(() => {
      expect(mocks.ipc.exportExcelReport).toHaveBeenCalledWith(
        expect.objectContaining({
          periodStart: '2026-12-14',
          periodEnd: '2026-12-18',
          holidays: ['2026-12-16'],
          outputDir: 'C:/exports',
        }),
      );
    });
    expect(await screen.findByText(exportResult.fileName)).toBeInTheDocument();
    expect(screen.getByText('TimeSheet_Trần Văn A')).toBeInTheDocument();
    expect(screen.getByText('UNMAPPED_EMPLOYEE')).toBeInTheDocument();
    expect(
      screen.getByText(
        'Nhân sự chưa có trong danh sách ánh xạ; đã dùng tên tạm.',
      ),
    ).toBeInTheDocument();
  });

  it('shows mapped error message on export failure and keeps state', async () => {
    mocks.ipc.exportExcelReport.mockRejectedValue(
      { code: 'NO_EMPLOYEES_IN_PERIOD', message: 'raw' },
    );
    render(<App />);
    await screen.findByLabelText(UI_MESSAGES.reportYearLabel);

    const startInput = screen.getByLabelText(
      UI_MESSAGES.reportPeriodStartLabel,
    );
    await userEvent.clear(startInput);
    await userEvent.type(startInput, '2026-12-14');

    await userEvent.click(
      screen.getByRole('button', { name: UI_MESSAGES.exportReport }),
    );

    expect(
      await screen.findByText(APP_ERROR_MESSAGES.NO_EMPLOYEES_IN_PERIOD),
    ).toBeInTheDocument();
    expect(
      screen.getByLabelText(UI_MESSAGES.reportPeriodStartLabel),
    ).toHaveValue('2026-12-14');
    expect(
      screen.getByLabelText(UI_MESSAGES.reportOutputDirLabel),
    ).toHaveValue('C:/output');
    expect(screen.queryByText(UI_MESSAGES.exportResultTitle)).not.toBeInTheDocument();
  });

  it('keeps the CSV session loaded on /timelog when navigating to /export', async () => {
    resetLocation('/#/timelog');
    mocks.openDialog.mockResolvedValueOnce(['C:/data/timelog_multi_users.csv']);
    render(<App />);

    const chooseButton = await screen.findByRole('button', {
      name: UI_MESSAGES.chooseCsvFiles,
    });
    await waitFor(() => expect(chooseButton).toBeEnabled());
    await userEvent.click(chooseButton);
    await waitFor(() => {
      expect(mocks.ipc.importTimelogFiles).toHaveBeenCalledWith([
        'C:/data/timelog_multi_users.csv',
      ]);
    });
    expect(await screen.findByText('timelog_multi_users.csv')).toBeInTheDocument();

    await userEvent.click(
      screen.getByRole('link', { name: 'Xuất báo cáo' }),
    );
    expect(
      await screen.findByText(
        new RegExp(`${UI_MESSAGES.sessionFilesLabel}:\\s*1`),
      ),
    ).toBeInTheDocument();
    expect(
      screen.getByText(
        new RegExp(`${UI_MESSAGES.sessionSummariesLabel}:\\s*1`),
      ),
    ).toBeInTheDocument();
    await screen.findByLabelText(UI_MESSAGES.reportYearLabel);
  });
});
