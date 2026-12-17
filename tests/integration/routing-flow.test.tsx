import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type {
  DailyUserSummary,
  FileEntry,
  RowWarning,
} from '@/models/generated/bindings';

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
vi.mock('@tauri-apps/plugin-dialog', () => ({
  open: mocks.openDialog,
}));
vi.mock('@tauri-apps/api/event', () => ({
  listen: mocks.listen,
}));

import App from '@/App';
import { UI_MESSAGES } from '@/constants/ui';

type TimelogSessionView = {
  files: FileEntry[];
  warnings: RowWarning[];
  summaries: DailyUserSummary[];
};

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

const emptyView: TimelogSessionView = {
  files: [],
  warnings: [],
  summaries: [],
};

const viewWithFile: TimelogSessionView = {
  files: [fileEntry],
  warnings: [warning],
  summaries: [summary],
};

function resetLocation() {
  window.history.replaceState(null, '', '/');
}

describe('routing flow integration', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    resetLocation();
    mocks.openDialog.mockResolvedValue(null);
    mocks.listen.mockResolvedValue(() => {});
    mocks.ipc.getTimelogSession.mockResolvedValue(emptyView);
    mocks.ipc.importTimelogFiles.mockResolvedValue(emptyView);
    mocks.ipc.removeTimelogFile.mockResolvedValue(emptyView);
    mocks.ipc.clearTimelogFiles.mockResolvedValue(emptyView);
    mocks.ipc.listEmployeeMappings.mockResolvedValue([]);
    mocks.ipc.saveEmployeeMappings.mockResolvedValue([]);
    mocks.ipc.getAppDefaults.mockResolvedValue({
      templatePath: 'C:/templates/template.xlsx',
      defaultOutputDir: 'C:/output',
      exportDate: '2026-12-17',
      standardDailyHours: 8,
      holidays: [],
      defaultMappingsCount: 0,
    });
  });

  it('redirects the index hash route to /timelog by default', async () => {
    render(<App />);

    expect(
      await screen.findByRole('heading', {
        name: UI_MESSAGES.timelogPageTitle,
      }),
    ).toBeInTheDocument();
    await waitFor(() => {
      expect(window.location.hash).toBe('#/timelog');
    });

    const timelogLink = screen.getByRole('link', { name: 'Timelog' });
    expect(timelogLink).toHaveAttribute('aria-current', 'page');
    expect(timelogLink.className).toContain('app-tab-active');
    expect(screen.getByRole('link', { name: 'Nhân sự' })).not.toHaveAttribute(
      'aria-current',
    );
    expect(
      screen.getByRole('link', { name: 'Xuất báo cáo' }),
    ).not.toHaveAttribute('aria-current');
  });

  it('navigates between routes with NavLink and updates active state', async () => {
    render(<App />);
    await screen.findByRole('heading', {
      name: UI_MESSAGES.timelogPageTitle,
    });

    await userEvent.click(screen.getByRole('link', { name: 'Nhân sự' }));
    expect(
      await screen.findByRole('heading', {
        name: UI_MESSAGES.employeesPageTitle,
      }),
    ).toBeInTheDocument();
    await waitFor(() => {
      expect(window.location.hash).toBe('#/employees');
    });
    expect(screen.getByRole('link', { name: 'Nhân sự' })).toHaveAttribute(
      'aria-current',
      'page',
    );
    expect(screen.getByRole('link', { name: 'Timelog' })).not.toHaveAttribute(
      'aria-current',
    );

    await userEvent.click(screen.getByRole('link', { name: 'Xuất báo cáo' }));
    expect(
      await screen.findByRole('heading', {
        name: UI_MESSAGES.exportPageTitle,
      }),
    ).toBeInTheDocument();
    await waitFor(() => {
      expect(window.location.hash).toBe('#/export');
    });
    expect(
      screen.getByRole('link', { name: 'Xuất báo cáo' }),
    ).toHaveAttribute('aria-current', 'page');

    await userEvent.click(screen.getByRole('link', { name: 'Timelog' }));
    expect(
      await screen.findByRole('heading', {
        name: UI_MESSAGES.timelogPageTitle,
      }),
    ).toBeInTheDocument();
    await waitFor(() => {
      expect(window.location.hash).toBe('#/timelog');
    });
  });

  it('falls back to /timelog for unknown routes', async () => {
    window.history.replaceState(null, '', '/#/unknown-route');
    render(<App />);

    expect(
      await screen.findByRole('heading', {
        name: UI_MESSAGES.timelogPageTitle,
      }),
    ).toBeInTheDocument();
    await waitFor(() => {
      expect(window.location.hash).toBe('#/timelog');
    });
  });

  it('keeps the CSV session across route changes and shares it with ExportPage', async () => {
    mocks.openDialog.mockResolvedValueOnce(['C:/data/timelog_multi_users.csv']);
    mocks.ipc.importTimelogFiles.mockResolvedValueOnce(viewWithFile);
    mocks.ipc.getTimelogSession.mockResolvedValueOnce(emptyView);

    render(<App />);

    const chooseButton = await screen.findByRole('button', {
      name: UI_MESSAGES.chooseCsvFiles,
    });
    await waitFor(() => expect(chooseButton).toBeEnabled());
    expect(mocks.ipc.getTimelogSession).toHaveBeenCalledTimes(1);

    await userEvent.click(chooseButton);
    await waitFor(() => {
      expect(mocks.ipc.importTimelogFiles).toHaveBeenCalledWith([
        'C:/data/timelog_multi_users.csv',
      ]);
    });
    expect(
      await screen.findByText('timelog_multi_users.csv'),
    ).toBeInTheDocument();
    expect(screen.getByText('Trần Văn A')).toBeInTheDocument();
    expect(
      screen.getByText('Giá trị giờ trong dòng không hợp lệ.'),
    ).toBeInTheDocument();

    await userEvent.click(screen.getByRole('link', { name: 'Nhân sự' }));
    expect(
      await screen.findByRole('heading', {
        name: UI_MESSAGES.employeesPageTitle,
      }),
    ).toBeInTheDocument();
    expect(
      screen.queryByText('timelog_multi_users.csv'),
    ).not.toBeInTheDocument();

    await userEvent.click(screen.getByRole('link', { name: 'Xuất báo cáo' }));
    expect(
      await screen.findByRole('heading', {
        name: UI_MESSAGES.exportPageTitle,
      }),
    ).toBeInTheDocument();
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

    await userEvent.click(screen.getByRole('link', { name: 'Timelog' }));
    expect(
      await screen.findByRole('heading', {
        name: UI_MESSAGES.timelogPageTitle,
      }),
    ).toBeInTheDocument();
    expect(screen.getByText('timelog_multi_users.csv')).toBeInTheDocument();
    expect(screen.getByText('Trần Văn A')).toBeInTheDocument();
    expect(
      screen.getByText('Giá trị giờ trong dòng không hợp lệ.'),
    ).toBeInTheDocument();
    expect(mocks.ipc.getTimelogSession).toHaveBeenCalledTimes(1);
    expect(mocks.ipc.importTimelogFiles).toHaveBeenCalledTimes(1);
  });
});
