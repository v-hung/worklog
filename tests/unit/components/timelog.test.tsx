import {
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter, Route, Routes } from 'react-router-dom';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { UI_MESSAGES } from '@/constants/ui';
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
    listHolidays: vi.fn(),
    saveHolidays: vi.fn(),
    getAppDefaults: vi.fn(),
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

import { TimelogSessionProvider } from '@/context/TimelogSessionContext';
import TimelogPage from '@/pages/TimelogPage';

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
  validRowCount: 6,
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

const summaryA17: DailyUserSummary = {
  user: 'Trần Văn A',
  date: '2026-12-17',
  mainWorkHours: 6.5,
  supportHours: 1.5,
  waitingHours: 0,
  overtimeHours: 0,
  totalHours: 8,
  comments: ['Comment A 17'],
};

const summaryA18: DailyUserSummary = {
  user: 'Trần Văn A',
  date: '2026-12-18',
  mainWorkHours: 4,
  supportHours: 0,
  waitingHours: 0,
  overtimeHours: 2,
  totalHours: 6,
  comments: ['Comment A 18'],
};

const summaryB: DailyUserSummary = {
  user: 'Nguyễn Thị B',
  date: '2026-12-17',
  mainWorkHours: 7.25,
  supportHours: 0,
  waitingHours: 0,
  overtimeHours: 0,
  totalHours: 7.25,
  comments: ['Comment B 17'],
};

const emptyView: TimelogSessionView = {
  files: [],
  warnings: [],
  summaries: [],
};

const viewWithTwoUsers: TimelogSessionView = {
  files: [fileEntry],
  warnings: [warning],
  summaries: [summaryA18, summaryA17, summaryB],
};

const defaults = {
  templatePath: 'C:/templates/template.xlsx',
  defaultOutputDir: 'C:/output',
  exportDate: '2026-12-17',
  standardDailyHours: 8,
  holidays: [],
  defaultMappingsCount: 0,
};

function makeManyUsers(count: number): TimelogSessionView {
  const summaries: DailyUserSummary[] = Array.from(
    { length: count },
    (_, index) => {
      const number = String(index + 1).padStart(2, '0');
      return {
        user: `User ${number}`,
        date: '2026-12-17',
        mainWorkHours: 8,
        supportHours: 0,
        waitingHours: 0,
        overtimeHours: 0,
        totalHours: 8,
        comments: [`Comment ${number}`],
      };
    },
  );
  return { files: [fileEntry], warnings: [], summaries };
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

function hasOverflowContainer(element: HTMLElement): boolean {
  let current: HTMLElement | null = element;
  for (let depth = 0; current && depth < 8; depth += 1) {
    const className = String(current.className ?? '');
    if (
      /(?:^|\s)overflow-(?:hidden|x-auto|x-scroll|x-hidden)(?:\s|$)/.test(
        className,
      ) ||
      current.getAttribute('data-slot') === 'carousel-content'
    ) {
      return true;
    }
    current = current.parentElement;
  }
  return false;
}

async function renderTimelogPage(initialView: TimelogSessionView) {
  mocks.ipc.getTimelogSession.mockResolvedValueOnce(initialView);
  const view = render(
    <TimelogSessionProvider>
      <MemoryRouter initialEntries={['/timelog']}>
        <Routes>
          <Route path="/timelog" element={<TimelogPage />} />
        </Routes>
      </MemoryRouter>
    </TimelogSessionProvider>,
  );
  await waitFor(() => {
    expect(mocks.ipc.getTimelogSession).toHaveBeenCalled();
  });
  return view;
}

describe('Timelog components', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    mocks.openDialog.mockResolvedValue(null);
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
    mocks.ipc.getAppDefaults.mockResolvedValue(defaults);
    mocks.ipc.previewReportCalendar.mockResolvedValue({
      periodStart: '2026-12-01',
      periodEnd: '2026-12-31',
      workingDays: 23,
      holidayDays: 0,
      weeks: [],
    });
  });

  it('TimelogToolbar disables Export with an accessible explanation when no files/personnel exist', async () => {
    await renderTimelogPage(emptyView);

    const exportButton = getExportButton();
    expect(exportButton).toBeDisabled();
    expect(getDateInputs().start).toHaveAttribute('type', 'date');
    expect(getDateInputs().end).toHaveAttribute('type', 'date');
    expect(
      screen.getByRole('button', { name: /chọn.*csv/i }),
    ).toBeInTheDocument();

    const describedBy = exportButton.getAttribute('aria-describedby');
    if (describedBy) {
      for (const id of describedBy.split(/\s+/)) {
        expect(
          document.getElementById(id)?.textContent?.trim().length,
        ).toBeGreaterThan(0);
      }
    }

    expect(
      screen.queryByRole('heading', { name: UI_MESSAGES.exportPageTitle }),
    ).not.toBeInTheDocument();
  });

  it('DateRangeFields validates empty, reversed and nonexistent dates with aria-invalid, aria-describedby and role=alert', async () => {
    await renderTimelogPage(viewWithTwoUsers);
    await screen.findByRole('tab', { name: /Trần Văn A/ });
    const { start, end } = getDateInputs();

    fireEvent.change(start, { target: { value: '' } });
    await waitFor(() => {
      expect(start).toHaveAttribute('aria-invalid', 'true');
    });
    const startErrorIds = start.getAttribute('aria-describedby');
    expect(startErrorIds).toBeTruthy();
    const startErrors = startErrorIds!
      .split(/\s+/)
      .map((id) => document.getElementById(id))
      .filter((element): element is HTMLElement => element !== null);
    expect(startErrors.length).toBeGreaterThan(0);
    expect(
      startErrors.some((element) => /ngày|từ ngày/i.test(element.textContent ?? '')),
    ).toBe(true);
    if (!(getExportButton() as HTMLButtonElement).disabled) {
      await userEvent.click(getExportButton());
    }
    expect(mocks.ipc.exportExcelReport).not.toHaveBeenCalled();

    fireEvent.change(start, { target: { value: '2026-12-20' } });
    fireEvent.change(end, { target: { value: '2026-12-14' } });
    await waitFor(() => {
      const alerts = screen.getAllByRole('alert');
      expect(
        alerts.some((element) =>
          /ngày bắt đầu|ngày kết thúc|khoảng ngày/i.test(
            element.textContent ?? '',
          ),
        ),
      ).toBe(true);
      expect(
        start.getAttribute('aria-invalid') === 'true' ||
          end.getAttribute('aria-invalid') === 'true',
      ).toBe(true);
    });
    if (!(getExportButton() as HTMLButtonElement).disabled) {
      await userEvent.click(getExportButton());
    }
    expect(mocks.ipc.exportExcelReport).not.toHaveBeenCalled();

    fireEvent.change(start, { target: { value: '2026-02-30' } });
    expect(start).toHaveValue('');
    await waitFor(() => {
      expect(start).toHaveAttribute('aria-invalid', 'true');
    });

    fireEvent.change(start, { target: { value: '2026-12-14' } });
    fireEvent.change(end, { target: { value: '2026-12-18' } });
    await waitFor(() => {
      expect(start).not.toHaveAttribute('aria-invalid', 'true');
      expect(end).not.toHaveAttribute('aria-invalid', 'true');
    });
  });

  it('PersonnelCarousel exposes 30+ tabs with active state, bounded overflow, accessible nav buttons and keyboard navigation', async () => {
    await renderTimelogPage(makeManyUsers(32));

    const tablist = await screen.findByRole('tablist');
    expect(hasOverflowContainer(tablist)).toBe(true);
    const tabs = await screen.findAllByRole('tab');
    expect(tabs).toHaveLength(32);
    expect(tabs[0]).toHaveAttribute('aria-selected', 'true');
    expect(tabs.every((tab) => tab.getAttribute('aria-controls'))).toBe(true);

    const carouselRegion = (tablist.closest(
      '[aria-roledescription="carousel"]',
    ) ?? tablist) as HTMLElement;
    const navButtons = within(carouselRegion)
      .getAllByRole('button')
      .filter(
        (button) => !/xóa/i.test(button.getAttribute('aria-label') ?? ''),
      );
    expect(navButtons.length).toBeGreaterThanOrEqual(2);
    for (const button of navButtons) {
      const accessibleName = (
        button.getAttribute('aria-label') ?? button.textContent ?? ''
      ).trim();
      expect(accessibleName.length).toBeGreaterThan(0);
    }

    const tab10 = screen.getByRole('tab', { name: /User 10/ });
    await userEvent.click(tab10);
    await waitFor(() => {
      expect(tab10).toHaveAttribute('aria-selected', 'true');
      expect(screen.getByText('Comment 10')).toBeInTheDocument();
    });
    expect(screen.queryByText('Comment 01')).not.toBeInTheDocument();

    tab10.focus();
    await userEvent.keyboard('{ArrowRight}');
    await waitFor(() => {
      expect(screen.getByRole('tab', { name: /User 11/ })).toHaveAttribute(
        'aria-selected',
        'true',
      );
    });
    await userEvent.keyboard('{ArrowLeft}');
    await waitFor(() => {
      expect(screen.getByRole('tab', { name: /User 10/ })).toHaveAttribute(
        'aria-selected',
        'true',
      );
    });
    await userEvent.keyboard('{Home}');
    await waitFor(() => {
      expect(screen.getByRole('tab', { name: /User 01/ })).toHaveAttribute(
        'aria-selected',
        'true',
      );
    });
    await userEvent.keyboard('{End}');
    await waitFor(() => {
      expect(screen.getByRole('tab', { name: /User 32/ })).toHaveAttribute(
        'aria-selected',
        'true',
      );
      expect(screen.getByText('Comment 32')).toBeInTheDocument();
    });
  });

  it('PersonnelTab delete requires explicit button + confirm, does not delete on drag, and keeps active selection when cancelling', async () => {
    await renderTimelogPage(viewWithTwoUsers);
    const tabA = await screen.findByRole('tab', { name: /Trần Văn A/ });
    expect(tabA).toHaveAttribute('aria-selected', 'true');

    const tablist = screen.getByRole('tablist');
    const carouselRegion =
      tablist.closest('[aria-roledescription="carousel"]') ?? tablist;
    for (let index = 0; index < 30; index += 1) {
      fireEvent.mouseDown(carouselRegion, { clientX: 180, clientY: 8 });
      fireEvent.mouseMove(carouselRegion, {
        clientX: 180 - index * 4,
        clientY: 8,
      });
      fireEvent.mouseUp(carouselRegion, { clientX: 60, clientY: 8 });
      fireEvent.pointerDown(carouselRegion, {
        clientX: 180,
        clientY: 8,
        pointerId: 1,
      });
      fireEvent.pointerMove(carouselRegion, {
        clientX: 180 - index * 4,
        clientY: 8,
        pointerId: 1,
      });
      fireEvent.pointerUp(carouselRegion, {
        clientX: 60,
        clientY: 8,
        pointerId: 1,
      });
    }
    expect(mocks.ipc.removeTimelogUser).not.toHaveBeenCalled();

    const deleteB = screen.getByRole('button', {
      name: /xóa.*Nguyễn Thị B/i,
    });
    await userEvent.click(deleteB);
    const dialogB = await screen.findByRole('dialog');
    expect(dialogB).toHaveTextContent('Nguyễn Thị B');
    expect(screen.getByRole('tab', { name: /Trần Văn A/ })).toHaveAttribute(
      'aria-selected',
      'true',
    );
    await userEvent.click(
      within(dialogB).getByRole('button', { name: UI_MESSAGES.cancel }),
    );
    expect(mocks.ipc.removeTimelogUser).not.toHaveBeenCalled();
    expect(screen.getByRole('tab', { name: /Trần Văn A/ })).toHaveAttribute(
      'aria-selected',
      'true',
    );

    mocks.ipc.removeTimelogUser.mockResolvedValueOnce({
      files: [fileEntry],
      warnings: [warning],
      summaries: [summaryB],
    });
    await userEvent.click(
      screen.getByRole('button', { name: /xóa.*Trần Văn A/i }),
    );
    const dialogA = await screen.findByRole('dialog');
    expect(dialogA).toHaveTextContent('Trần Văn A');
    const confirmA = within(dialogA)
      .getAllByRole('button')
      .find(
        (button) =>
          /xóa|xác nhận|đồng ý/i.test(button.textContent ?? '') &&
          button.textContent !== UI_MESSAGES.cancel,
      );
    if (!confirmA) {
      throw new Error('Confirm button not found in dialog');
    }
    await userEvent.click(confirmA);
    await waitFor(() => {
      expect(mocks.ipc.removeTimelogUser).toHaveBeenCalledWith('Trần Văn A');
    });
    await waitFor(() => {
      expect(
        screen.queryByRole('tab', { name: /Trần Văn A/ }),
      ).not.toBeInTheDocument();
    });
    expect(screen.getByRole('tab', { name: /Nguyễn Thị B/ })).toHaveAttribute(
      'aria-selected',
      'true',
    );
    expect(screen.getByText('Comment B 17')).toBeInTheDocument();
    expect(mocks.ipc.saveEmployeeMappings).not.toHaveBeenCalled();
    expect(mocks.ipc.removeTimelogFile).not.toHaveBeenCalled();
    expect(mocks.ipc.clearTimelogFiles).not.toHaveBeenCalled();
  });

  it('DailySummaryTable renders only the selected user, sorts dates ascending, and remains a table when empty', async () => {
    const first = await renderTimelogPage(viewWithTwoUsers);
    await screen.findByRole('tab', { name: /Trần Văn A/ });

    const table = screen.getByRole('table');
    const rows = within(table).getAllByRole('row');
    expect(rows.length).toBeGreaterThanOrEqual(3);
    expect(rows[1]).toHaveTextContent('2026-12-17');
    expect(rows[1]).toHaveTextContent('Comment A 17');
    expect(rows[2]).toHaveTextContent('2026-12-18');
    expect(rows[2]).toHaveTextContent('Comment A 18');
    expect(screen.queryByText('Comment B 17')).not.toBeInTheDocument();

    await userEvent.click(screen.getByRole('tab', { name: /Nguyễn Thị B/ }));
    await waitFor(() => {
      expect(screen.getByText('Comment B 17')).toBeInTheDocument();
    });
    expect(screen.queryByText('Comment A 17')).not.toBeInTheDocument();
    expect(screen.queryByText('Comment A 18')).not.toBeInTheDocument();
    expect(screen.getByRole('table')).toBeInTheDocument();
    first.unmount();

    await renderTimelogPage({
      files: [fileEntry],
      warnings: [],
      summaries: [],
    });
    const emptyTable = await screen.findByRole('table');
    expect(emptyTable).toBeInTheDocument();
    expect(
      screen.getByText(
        /chưa có dữ liệu|không có dữ liệu|chưa có nhân sự/i,
      ),
    ).toBeInTheDocument();
  });
});
