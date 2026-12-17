import { fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { UI_MESSAGES } from '@/constants/ui';
import { SETTINGS_MESSAGES } from '@/constants/settings';
import { getRouteLabel } from '@/constants/routes';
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
    removeTimelogUser: vi.fn(),
    listEmployeeMappings: vi.fn(),
    saveEmployeeMappings: vi.fn(),
    importEmployeeMappingsCsv: vi.fn(),
    exportEmployeeMappingsCsv: vi.fn(),
    getAppDefaults: vi.fn(),
    getHolidayConfig: vi.fn(),
    saveHolidayConfig: vi.fn(),
    listHolidays: vi.fn(),
    saveHolidays: vi.fn(),
    addHoliday: vi.fn(),
    updateHoliday: vi.fn(),
    deleteHoliday: vi.fn(),
    importHolidaysCsv: vi.fn(),
    exportHolidaysCsv: vi.fn(),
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

const emptyView = { files: [], warnings: [], summaries: [] };

const fileEntry: FileEntry = {
  id: 'file-1',
  fileName: 'timelog_multi_users.csv',
  path: 'C:/data/timelog_multi_users.csv',
  loadedOrder: 0,
  rowCount: 4,
  validRowCount: 4,
  warningCount: 0,
  status: 'OK',
};

const warning: RowWarning = {
  fileId: 'file-1',
  fileName: 'timelog_multi_users.csv',
  line: 3,
  field: 'Hours',
  code: 'CSV_INVALID_HOURS',
  message: 'Giá trị giờ trong dòng không hợp lệ.',
};

const summaryA: DailyUserSummary = {
  user: 'Trần Văn A',
  date: '2026-12-17',
  mainWorkHours: 6.5,
  supportHours: 1.5,
  waitingHours: 0,
  overtimeHours: 0,
  totalHours: 8,
  comments: ['Phát triển API'],
};

const summaryB: DailyUserSummary = {
  user: 'Nguyễn Thị B',
  date: '2026-12-18',
  mainWorkHours: 7.25,
  supportHours: 0,
  waitingHours: 0,
  overtimeHours: 0,
  totalHours: 7.25,
  comments: ['Phát triển báo cáo'],
};

const viewWithUsers = {
  files: [fileEntry],
  warnings: [warning],
  summaries: [summaryA, summaryB],
};

function setLocation(hash: string) {
  window.history.replaceState(null, '', hash);
}

function dateInputs(): { start: HTMLElement; end: HTMLElement } {
  return {
    start: screen.getByLabelText(/từ ngày/i),
    end: screen.getByLabelText(/đến ngày/i),
  };
}

async function setDateRange(start: string, end: string) {
  const inputs = dateInputs();
  fireEvent.change(inputs.start, { target: { value: start } });
  fireEvent.change(inputs.end, { target: { value: end } });
  await waitFor(() => {
    expect(inputs.start).toHaveValue(start);
    expect(inputs.end).toHaveValue(end);
  });
}

describe('routing flow integration (002 Settings routes)', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    setLocation('/');
    mocks.openDialog.mockResolvedValue(null);
    mocks.saveDialog.mockResolvedValue(null);
    mocks.listen.mockResolvedValue(() => {});
    mocks.ipc.getTimelogSession.mockResolvedValue(emptyView);
    mocks.ipc.importTimelogFiles.mockResolvedValue(emptyView);
    mocks.ipc.removeTimelogFile.mockResolvedValue(emptyView);
    mocks.ipc.clearTimelogFiles.mockResolvedValue(emptyView);
    mocks.ipc.removeTimelogUser.mockResolvedValue(emptyView);
    mocks.ipc.listEmployeeMappings.mockResolvedValue([]);
    mocks.ipc.saveEmployeeMappings.mockResolvedValue([]);
    mocks.ipc.listHolidays.mockResolvedValue({ version: 2, holidays: [] });
    mocks.ipc.saveHolidays.mockResolvedValue({ version: 2, holidays: [] });
    mocks.ipc.getAppDefaults.mockResolvedValue({
      templatePath: 'C:/templates/template.xlsx',
      defaultOutputDir: 'C:/output',
      exportDate: '2026-12-17',
      standardDailyHours: 8,
      holidays: [],
      defaultMappingsCount: 0,
    });
    mocks.ipc.previewReportCalendar.mockResolvedValue({
      periodStart: '2026-12-14',
      periodEnd: '2026-12-18',
      workingDays: 5,
      holidayDays: 0,
      weeks: [],
    });
  });

  it('redirects the index route to /timelog and renders only Timelog/Settings navigation links', async () => {
    render(<App />);

    expect(
      await screen.findByRole('heading', {
        name: UI_MESSAGES.timelogPageTitle,
      }),
    ).toBeInTheDocument();
    await waitFor(() => {
      expect(window.location.hash).toBe('#/timelog');
    });

    const navigation = screen.getByRole('navigation', {
      name: UI_MESSAGES.navigationLabel,
    });
    const links = within(navigation).getAllByRole('link');
    expect(links).toHaveLength(2);

    const timelogLink = within(navigation).getByRole('link', {
      name: getRouteLabel('timelog'),
    });
    const settingsLink = within(navigation).getByRole('link', {
      name: getRouteLabel('settings'),
    });
    expect(timelogLink).toHaveAttribute('aria-current', 'page');
    expect(settingsLink).not.toHaveAttribute('aria-current');
    expect(
      within(navigation).queryByRole('link', { name: /nhân sự/i }),
    ).not.toBeInTheDocument();
    expect(
      within(navigation).queryByRole('link', { name: /xuất báo cáo/i }),
    ).not.toBeInTheDocument();
  });

  it('navigates to /settings and switches between /settings/mapping and /settings/holidays', async () => {
    render(<App />);
    await screen.findByRole('heading', { name: UI_MESSAGES.timelogPageTitle });

    const navigation = screen.getByRole('navigation', {
      name: UI_MESSAGES.navigationLabel,
    });
    await userEvent.click(
      within(navigation).getByRole('link', { name: getRouteLabel('settings') }),
    );

    expect(
      await screen.findByRole('heading', { name: SETTINGS_MESSAGES.pageTitle }),
    ).toBeInTheDocument();
    await waitFor(() => {
      expect(window.location.hash).toBe('#/settings/mapping');
    });
    expect(
      screen.getByRole('link', { name: SETTINGS_MESSAGES.mappingTab }),
    ).toHaveAttribute('aria-current', 'page');
    expect(
      screen.getByRole('link', { name: SETTINGS_MESSAGES.holidaysTab }),
    ).not.toHaveAttribute('aria-current');

    await userEvent.click(
      screen.getByRole('link', { name: SETTINGS_MESSAGES.holidaysTab }),
    );
    await waitFor(() => {
      expect(window.location.hash).toBe('#/settings/holidays');
    });
    expect(
      screen.getByRole('link', { name: SETTINGS_MESSAGES.holidaysTab }),
    ).toHaveAttribute('aria-current', 'page');
    expect(
      screen.getByRole('link', { name: SETTINGS_MESSAGES.mappingTab }),
    ).not.toHaveAttribute('aria-current');
    expect(
      await screen.findByText(SETTINGS_MESSAGES.holidaysEmptyTitle),
    ).toBeInTheDocument();
  });

  it('redirects /settings to /settings/mapping by default', async () => {
    setLocation('/#/settings');
    render(<App />);

    expect(
      await screen.findByRole('heading', { name: SETTINGS_MESSAGES.pageTitle }),
    ).toBeInTheDocument();
    await waitFor(() => {
      expect(window.location.hash).toBe('#/settings/mapping');
    });
    expect(
      screen.getByRole('link', { name: SETTINGS_MESSAGES.mappingTab }),
    ).toHaveAttribute('aria-current', 'page');
  });

  it('redirects legacy /employees to /settings/mapping without rendering the old page', async () => {
    setLocation('/#/employees');
    render(<App />);

    expect(
      await screen.findByRole('heading', { name: SETTINGS_MESSAGES.pageTitle }),
    ).toBeInTheDocument();
    await waitFor(() => {
      expect(window.location.hash).toBe('#/settings/mapping');
    });
    expect(
      screen.queryByRole('heading', {
        name: UI_MESSAGES.employeesPageTitle,
      }),
    ).not.toBeInTheDocument();
    expect(
      screen.getByRole('link', { name: SETTINGS_MESSAGES.mappingTab }),
    ).toHaveAttribute('aria-current', 'page');
  });

  it('redirects legacy /export to /timelog and never renders the removed ExportPage', async () => {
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
    expect(
      screen.queryByRole('heading', {
        name: UI_MESSAGES.exportPageTitle,
      }),
    ).not.toBeInTheDocument();
    expect(
      screen.queryByLabelText(UI_MESSAGES.reportYearLabel),
    ).not.toBeInTheDocument();
  });

  it('falls back to /timelog for unknown routes', async () => {
    setLocation('/#/unknown-route');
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

  it('supports keyboard activation of the header navigation links', async () => {
    render(<App />);
    await screen.findByRole('heading', {
      name: UI_MESSAGES.timelogPageTitle,
    });
    const navigation = screen.getByRole('navigation', {
      name: UI_MESSAGES.navigationLabel,
    });
    const timelogLink = within(navigation).getByRole('link', {
      name: getRouteLabel('timelog'),
    });
    const settingsLink = within(navigation).getByRole('link', {
      name: getRouteLabel('settings'),
    });
    timelogLink.focus();
    const user = userEvent.setup();
    await user.tab();
    expect(settingsLink).toHaveFocus();
    await user.keyboard('{Enter}');
    expect(
      await screen.findByRole('heading', {
        name: SETTINGS_MESSAGES.pageTitle,
      }),
    ).toBeInTheDocument();
    await waitFor(() => {
      expect(window.location.hash).toBe('#/settings/mapping');
    });
  });

  it('preserves loaded files, warnings, summaries, dateRange and selectedUser across Timelog <-> Settings and rehydrates once', async () => {
    mocks.openDialog.mockResolvedValueOnce(['C:/data/timelog_multi_users.csv']);
    mocks.ipc.importTimelogFiles.mockResolvedValueOnce(viewWithUsers);

    render(<App />);
    await screen.findByRole('heading', { name: UI_MESSAGES.timelogPageTitle });

    await waitFor(() => {
      expect(mocks.ipc.getTimelogSession).toHaveBeenCalledTimes(1);
    });

    const chooseButton = await screen.findByRole('button', {
      name: /chọn.*csv/i,
    });
    await waitFor(() => expect(chooseButton).toBeEnabled());
    await userEvent.click(chooseButton);

    await waitFor(() => {
      expect(mocks.ipc.importTimelogFiles).toHaveBeenCalledWith([
        'C:/data/timelog_multi_users.csv',
      ]);
    });
    await waitFor(() => expect(screen.getAllByRole('tab')).toHaveLength(2));
    expect(
      screen.getByText('Giá trị giờ trong dòng không hợp lệ.'),
    ).toBeInTheDocument();

    await setDateRange('2026-12-14', '2026-12-18');

    const userBTab = screen.getAllByRole('tab', {
      name: /Nguyễn Thị B/,
    })[0];
    await userEvent.click(userBTab);
    await waitFor(() => {
      expect(userBTab).toHaveAttribute('aria-selected', 'true');
    });
    expect(await screen.findByText('Phát triển báo cáo')).toBeInTheDocument();

    const navigation = screen.getByRole('navigation', {
      name: UI_MESSAGES.navigationLabel,
    });
    await userEvent.click(
      within(navigation).getByRole('link', { name: getRouteLabel('settings') }),
    );
    expect(
      await screen.findByRole('heading', { name: SETTINGS_MESSAGES.pageTitle }),
    ).toBeInTheDocument();

    await userEvent.click(
      within(navigation).getByRole('link', { name: getRouteLabel('timelog') }),
    );
    expect(
      await screen.findByRole('heading', { name: UI_MESSAGES.timelogPageTitle }),
    ).toBeInTheDocument();

    expect(
      screen.getAllByText('timelog_multi_users.csv').length,
    ).toBeGreaterThan(0);
    expect(
      screen.getByText('Giá trị giờ trong dòng không hợp lệ.'),
    ).toBeInTheDocument();
    const inputs = dateInputs();
    expect(inputs.start).toHaveValue('2026-12-14');
    expect(inputs.end).toHaveValue('2026-12-18');
    const selectedTab = screen.getByRole('tab', {
      name: /Nguyễn Thị B/,
    });
    expect(selectedTab).toHaveAttribute('aria-selected', 'true');
    expect(screen.getByText('Phát triển báo cáo')).toBeInTheDocument();
    expect(
      screen.queryByText('Phát triển API'),
    ).not.toBeInTheDocument();
    expect(mocks.ipc.getTimelogSession).toHaveBeenCalledTimes(1);
  });
});
