import {
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from '@testing-library/react';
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
    removeTimelogUser: vi.fn(),
    listEmployeeMappings: vi.fn(),
    saveEmployeeMappings: vi.fn(),
    getAppDefaults: vi.fn(),
    getHolidayConfig: vi.fn(),
    saveHolidayConfig: vi.fn(),
    listHolidays: vi.fn(),
    saveHolidays: vi.fn(),
    previewReportCalendar: vi.fn(),
    exportExcelReport: vi.fn(),
  },
  openDialog: vi.fn(),
  saveDialog: vi.fn(),
  listen: vi.fn(),
}));

vi.mock('@/services/ipc', () => mocks.ipc);
vi.mock('@tauri-apps/plugin-dialog', () => ({
  open: mocks.openDialog,
  save: mocks.saveDialog,
}));
vi.mock('@tauri-apps/api/event', () => ({
  listen: mocks.listen,
}));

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
  // Stale defaults holidays must not override current Settings holidays.
  holidays: ['2026-01-01'],
  defaultMappingsCount: 1,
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
      ],
    },
  ],
};

const exportResult: ExportResult = {
  outputPath: 'C:/output/実績稼働時間管理表_製造第二課-20261214-20261218(1).xlsx',
  fileName: '実績稼働時間管理表_製造第二課-20261214-20261218(1).xlsx',
  sheetNames: ['実績稼働時間', '集計_Dashboard', 'TimeSheet_HungNV'],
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
    {
      fileName: 'Nguyễn Thị B',
      line: 0,
      field: 'shortName',
      code: 'SHORT_NAME_COLLISION',
      message: 'Tên viết tắt bị trùng; đã dùng tên tạm kèm hậu tố.',
    },
  ],
};

function setLocation(hash: string) {
  window.history.replaceState(null, '', hash);
}

function getExportButton(): HTMLElement {
  return screen.getByRole('button', { name: /export|xuất báo cáo/i });
}

function getDateInputs(): { start: HTMLElement; end: HTMLElement } {
  return {
    start: screen.getByLabelText(/từ ngày/i),
    end: screen.getByLabelText(/đến ngày/i),
  };
}

async function setDateRange(start: string, end: string) {
  const inputs = getDateInputs();
  fireEvent.change(inputs.start, { target: { value: start } });
  fireEvent.change(inputs.end, { target: { value: end } });
  await waitFor(() => {
    expect(inputs.start).toHaveValue(start);
    expect(inputs.end).toHaveValue(end);
  });
}

describe('export flow integration on /timelog', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    setLocation('/#/timelog');
    mocks.openDialog.mockResolvedValue(null);
    mocks.saveDialog.mockResolvedValue(null);
    mocks.listen.mockResolvedValue(() => {});
    mocks.ipc.getTimelogSession.mockResolvedValue(viewWithFile);
    mocks.ipc.importTimelogFiles.mockResolvedValue(viewWithFile);
    mocks.ipc.removeTimelogFile.mockResolvedValue(emptyView);
    mocks.ipc.clearTimelogFiles.mockResolvedValue(emptyView);
    mocks.ipc.removeTimelogUser.mockResolvedValue(emptyView);
    mocks.ipc.listEmployeeMappings.mockResolvedValue([]);
    mocks.ipc.getAppDefaults.mockResolvedValue(defaults);
    mocks.ipc.listHolidays.mockResolvedValue({
      version: 2,
      holidays: [{ date: '2026-12-16', name: 'Ngày lễ giữa tuần' }],
    });
    mocks.ipc.previewReportCalendar.mockResolvedValue(calendar);
    mocks.ipc.exportExcelReport.mockResolvedValue(exportResult);
  });

  it('uses the selected period and latest holidays from Settings, and renders ExportResultPanel with warnings', async () => {
    render(<App />);

    await screen.findByRole('heading', { name: UI_MESSAGES.timelogPageTitle });
    expect(await screen.findByRole('tab', { name: /Trần Văn A/ })).toHaveAttribute(
      'aria-selected',
      'true',
    );
    await setDateRange('2026-12-14', '2026-12-18');

    // Holidays are read from Settings right before export, not from stale defaults.
    mocks.ipc.listHolidays.mockResolvedValue({
      version: 2,
      holidays: [{ date: '2026-12-16', name: 'Thành lập mới' }],
    });

    await userEvent.click(getExportButton());

    await waitFor(() => {
      expect(mocks.ipc.exportExcelReport).toHaveBeenCalledTimes(1);
    });
    const exportConfig = mocks.ipc.exportExcelReport.mock.calls[0][0];
    expect(exportConfig).toMatchObject({
      year: 2026,
      month: 12,
      periodStart: '2026-12-14',
      periodEnd: '2026-12-18',
      standardDailyHours: 8,
      holidays: ['2026-12-16'],
      outputDir: 'C:/output',
      templatePath: 'C:/templates/template.xlsx',
    });
    expect(exportConfig).not.toHaveProperty('standardDays');
    expect(exportConfig).not.toHaveProperty('exportDate');
    expect(mocks.ipc.listHolidays).toHaveBeenCalled();

    expect(await screen.findByText(exportResult.fileName)).toBeInTheDocument();
    expect(screen.getByText(exportResult.outputPath)).toBeInTheDocument();
    for (const sheetName of exportResult.sheetNames) {
      expect(screen.getByText(sheetName)).toBeInTheDocument();
    }
    expect(screen.getByText('UNMAPPED_EMPLOYEE')).toBeInTheDocument();
    expect(screen.getByText('SHORT_NAME_COLLISION')).toBeInTheDocument();
    const warningAlert = screen
      .getByText('UNMAPPED_EMPLOYEE')
      .closest('[role="alert"]');
    expect(warningAlert).not.toBeNull();
    expect(warningAlert?.querySelector('svg')).not.toBeNull();
    expect(
      screen.getByText(
        'Nhân sự chưa có trong danh sách ánh xạ; đã dùng tên tạm.',
      ),
    ).toBeInTheDocument();
    expect(
      screen.getByText(
        'Tên viết tắt bị trùng; đã dùng tên tạm kèm hậu tố.',
      ),
    ).toBeInTheDocument();

    expect(
      screen.queryByRole('heading', { name: UI_MESSAGES.exportPageTitle }),
    ).not.toBeInTheDocument();
    expect(
      screen.queryByLabelText(UI_MESSAGES.reportYearLabel),
    ).not.toBeInTheDocument();
  });

  it.each([
    ['NO_EMPLOYEES_IN_PERIOD'],
    ['INVALID_REPORT_CONFIG'],
  ] as const)(
    'shows %s errors on /timelog and preserves files, date range and selected personnel',
    async (errorCode) => {
      mocks.ipc.exportExcelReport.mockRejectedValueOnce({
        code: errorCode,
        message: 'raw backend error',
      });

      render(<App />);
      await screen.findByRole('heading', {
        name: UI_MESSAGES.timelogPageTitle,
      });
      const activeTab = await screen.findByRole('tab', {
        name: /Trần Văn A/,
      });
      expect(activeTab).toHaveAttribute('aria-selected', 'true');
      await setDateRange('2026-12-14', '2026-12-18');

      await userEvent.click(getExportButton());

      expect(
        await screen.findByText(APP_ERROR_MESSAGES[errorCode]),
      ).toBeInTheDocument();
      expect(screen.getByText('timelog_multi_users.csv')).toBeInTheDocument();
      expect(
        screen.getByText('Giá trị giờ trong dòng không hợp lệ.'),
      ).toBeInTheDocument();
      const inputs = getDateInputs();
      expect(inputs.start).toHaveValue('2026-12-14');
      expect(inputs.end).toHaveValue('2026-12-18');
      expect(screen.getByRole('tab', { name: /Trần Văn A/ })).toHaveAttribute(
        'aria-selected',
        'true',
      );
      expect(screen.getByText('Phát triển API')).toBeInTheDocument();
      expect(
        screen.queryByText(UI_MESSAGES.exportResultTitle),
      ).not.toBeInTheDocument();
      const exportConfig = mocks.ipc.exportExcelReport.mock.calls[0][0];
      expect(exportConfig).not.toHaveProperty('standardDays');
      expect(exportConfig).not.toHaveProperty('exportDate');
    },
  );

  it('redirects legacy /export to /timelog without rendering a separate Export page and keeps the loaded session', async () => {
    setLocation('/#/export');
    render(<App />);

    expect(
      await screen.findByRole('heading', {
        name: UI_MESSAGES.timelogPageTitle,
      }),
    ).toBeInTheDocument();
    await waitFor(() => {
      expect(window.location.hash).toBe('#/timelog');
    });
    expect(screen.getByText('timelog_multi_users.csv')).toBeInTheDocument();
    await waitFor(() => {
      expect(mocks.ipc.getTimelogSession).toHaveBeenCalledTimes(1);
    });
    expect(
      screen.queryByRole('heading', { name: UI_MESSAGES.exportPageTitle }),
    ).not.toBeInTheDocument();
    expect(
      screen.queryByLabelText(UI_MESSAGES.reportYearLabel),
    ).not.toBeInTheDocument();
    const main = screen.getByRole('main');
    expect(
      within(main).getByRole('heading', { name: UI_MESSAGES.timelogPageTitle }),
    ).toBeInTheDocument();
  });
});
