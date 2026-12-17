import {
  act,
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

const fileMulti: FileEntry = {
  id: 'file-1',
  fileName: 'timelog_multi_users.csv',
  path: 'C:/data/timelog_multi_users.csv',
  loadedOrder: 0,
  rowCount: 6,
  validRowCount: 6,
  warningCount: 0,
  status: 'OK',
};

const fileInvalid: FileEntry = {
  id: 'file-2',
  fileName: 'timelog_invalid_rows.csv',
  path: 'C:/data/timelog_invalid_rows.csv',
  loadedOrder: 1,
  rowCount: 9,
  validRowCount: 8,
  warningCount: 1,
  status: 'WITH_WARNINGS',
};

const warningInvalidHours: RowWarning = {
  fileId: 'file-2',
  fileName: 'timelog_invalid_rows.csv',
  line: 3,
  field: 'Hours',
  code: 'CSV_INVALID_HOURS',
  message: 'Giá trị giờ trong dòng không hợp lệ.',
};

const summaryTran: DailyUserSummary = {
  user: 'Trần Văn A',
  date: '2026-12-17',
  mainWorkHours: 6.5,
  supportHours: 1.5,
  waitingHours: 0,
  overtimeHours: 0,
  totalHours: 8,
  comments: ['Phát triển API'],
};

const summaryNguyen: DailyUserSummary = {
  user: 'Nguyễn Thị B',
  date: '2026-12-18',
  mainWorkHours: 7.25,
  supportHours: 0,
  waitingHours: 0,
  overtimeHours: 0,
  totalHours: 7.25,
  comments: ['Phát triển báo cáo'],
};

const emptyView: TimelogSessionView = {
  files: [],
  warnings: [],
  summaries: [],
};

const viewWithBothFiles: TimelogSessionView = {
  files: [fileMulti, fileInvalid],
  warnings: [warningInvalidHours],
  summaries: [summaryTran, summaryNguyen],
};

const viewAfterRemoveInvalid: TimelogSessionView = {
  files: [fileMulti],
  warnings: [],
  summaries: [summaryTran],
};

const defaults = {
  templatePath: 'C:/templates/template.xlsx',
  defaultOutputDir: 'C:/output',
  exportDate: '2026-12-17',
  standardDailyHours: 8,
  holidays: [],
  defaultMappingsCount: 0,
};

function getExportButton(): HTMLElement {
  return screen.getByRole('button', {
    name: /export|xuất báo cáo/i,
  });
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
      )
    ) {
      return true;
    }
    if (current.getAttribute('data-slot') === 'carousel-content') {
      return true;
    }
    current = current.parentElement;
  }
  return false;
}

async function renderTimelogPage(initialView: TimelogSessionView = emptyView) {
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

async function confirmOpenDialog() {
  const dialog = await screen.findByRole('dialog');
  const confirmButton = within(dialog)
    .getAllByRole('button')
    .find(
      (button) =>
        /xóa|xác nhận|đồng ý/i.test(button.textContent ?? '') &&
        button.textContent !== UI_MESSAGES.cancel,
    );
  if (!confirmButton) {
    throw new Error('Confirm button not found in dialog');
  }
  await userEvent.click(confirmButton);
}

async function importViaDialog(
  paths: string[],
  view: TimelogSessionView,
): Promise<void> {
  mocks.openDialog.mockResolvedValueOnce(paths);
  mocks.ipc.importTimelogFiles.mockResolvedValueOnce(view);
  const chooseButton = screen.getByRole('button', {
    name: /chọn.*csv/i,
  });
  await userEvent.click(chooseButton);
  await waitFor(() => {
    expect(mocks.ipc.importTimelogFiles).toHaveBeenCalledWith(paths);
  });
}

function makeManyUsers(count: number): TimelogSessionView {
  const users: DailyUserSummary[] = Array.from({ length: count }, (_, index) => {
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
  });
  return {
    files: [fileMulti],
    warnings: [],
    summaries: users,
  };
}

describe('Timelog flow integration', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    mocks.openDialog.mockResolvedValue(null);
    mocks.listen.mockResolvedValue(() => {});
    mocks.ipc.getTimelogSession.mockResolvedValue(emptyView);
    mocks.ipc.importTimelogFiles.mockResolvedValue(emptyView);
    mocks.ipc.removeTimelogFile.mockResolvedValue(emptyView);
    mocks.ipc.clearTimelogFiles.mockResolvedValue(emptyView);
    mocks.ipc.removeTimelogUser.mockResolvedValue(emptyView);
    mocks.ipc.getAppDefaults.mockResolvedValue(defaults);
    mocks.ipc.listHolidays.mockResolvedValue({ version: 2, holidays: [] });
    mocks.ipc.previewReportCalendar.mockResolvedValue({
      periodStart: '2026-12-01',
      periodEnd: '2026-12-31',
      workingDays: 23,
      holidayDays: 0,
      weeks: [],
    });
    mocks.ipc.listEmployeeMappings.mockResolvedValue([]);
  });

  it('renders one compact toolbar with CSV selection, date range and Export controls', async () => {
    await renderTimelogPage();

    expect(
      await screen.findByRole('button', { name: /chọn.*csv/i }),
    ).toBeInTheDocument();
    const inputs = getDateInputs();
    expect(inputs.start).toHaveAttribute('type', 'date');
    expect(inputs.end).toHaveAttribute('type', 'date');
    expect(getExportButton()).toBeInTheDocument();
    expect(getExportButton()).toBeDisabled();

    expect(
      screen.queryByRole('heading', { name: UI_MESSAGES.exportPageTitle }),
    ).not.toBeInTheDocument();
    expect(
      screen.queryByLabelText(UI_MESSAGES.reportYearLabel),
    ).not.toBeInTheDocument();
  });

  it('imports multiple CSV files, shows file list/warnings immediately and updates data after confirmed file removal', async () => {
    await renderTimelogPage();
    await importViaDialog(
      [
        'C:/data/timelog_multi_users.csv',
        'C:/data/timelog_invalid_rows.csv',
      ],
      viewWithBothFiles,
    );

    expect(await screen.findByText('timelog_multi_users.csv')).toBeInTheDocument();
    expect(screen.getByText('timelog_invalid_rows.csv')).toBeInTheDocument();
    expect(
      screen.getByText('Giá trị giờ trong dòng không hợp lệ.'),
    ).toBeInTheDocument();
    expect(await screen.findByText('Phát triển API')).toBeInTheDocument();

    const removeInvalidButton = screen.getByRole('button', {
      name: /xóa.*timelog_invalid_rows\.csv/i,
    });
    await userEvent.click(removeInvalidButton);

    const cancelDialog = await screen.findByRole('dialog');
    expect(cancelDialog).toHaveTextContent('timelog_invalid_rows.csv');
    await userEvent.click(
      within(cancelDialog).getByRole('button', {
        name: UI_MESSAGES.cancel,
      }),
    );
    expect(mocks.ipc.removeTimelogFile).not.toHaveBeenCalled();
    expect(screen.getByText('timelog_invalid_rows.csv')).toBeInTheDocument();

    mocks.ipc.removeTimelogFile.mockResolvedValueOnce(viewAfterRemoveInvalid);
    await userEvent.click(removeInvalidButton);
    await confirmOpenDialog();

    await waitFor(() => {
      expect(mocks.ipc.removeTimelogFile).toHaveBeenCalledWith('file-2');
    });
    await waitFor(() => {
      expect(
        screen.queryByText('timelog_invalid_rows.csv'),
      ).not.toBeInTheDocument();
    });
    expect(
      screen.queryByText('Giá trị giờ trong dòng không hợp lệ.'),
    ).not.toBeInTheDocument();
    expect(await screen.findByText('Phát triển API')).toBeInTheDocument();

    mocks.ipc.clearTimelogFiles.mockResolvedValueOnce(emptyView);
    await userEvent.click(
      screen.getByRole('button', { name: /xóa tất cả|xóa hết/i }),
    );
    await confirmOpenDialog();
    await waitFor(() => {
      expect(mocks.ipc.clearTimelogFiles).toHaveBeenCalledTimes(1);
    });
    await waitFor(() => {
      expect(
        screen.queryByText('timelog_multi_users.csv'),
      ).not.toBeInTheDocument();
    });
    expect(
      screen.queryByRole('tab', { name: /Trần Văn A/ }),
    ).not.toBeInTheDocument();
    expect(getExportButton()).toBeDisabled();
  });

  it('explains why Export is disabled when no files or no personnel are loaded', async () => {
    const firstRender = await renderTimelogPage();
    const exportButton = getExportButton();
    expect(exportButton).toBeDisabled();
    const describedBy = exportButton.getAttribute('aria-describedby');
    if (describedBy) {
      for (const id of describedBy.split(/\s+/)) {
        expect(document.getElementById(id)?.textContent?.trim().length).toBeGreaterThan(0);
      }
    }
    firstRender.unmount();

    await renderTimelogPage({
      files: [fileMulti],
      warnings: [],
      summaries: [],
    });
    const noPersonnelExport = getExportButton();
    expect(noPersonnelExport).toBeDisabled();
  });

  it('shows 30+ personnel tabs in a bounded horizontal carousel with keyboard selection and no delete on drag', async () => {
    const many = makeManyUsers(35);
    await renderTimelogPage(many);

    const tablist = await screen.findByRole('tablist');
    expect(hasOverflowContainer(tablist)).toBe(true);

    const tabs = await screen.findAllByRole('tab');
    expect(tabs).toHaveLength(35);
    const firstTab = tabs[0];
    expect(firstTab).toHaveAttribute('aria-selected', 'true');
    expect(firstTab).toHaveAttribute('aria-controls');
    expect(firstTab.getAttribute('aria-controls')?.trim().length).toBeGreaterThan(0);
    expect(screen.getByRole('table')).toBeInTheDocument();

    const tab15 = screen.getByRole('tab', { name: /User 15/ });
    await userEvent.click(tab15);
    await waitFor(() => {
      expect(tab15).toHaveAttribute('aria-selected', 'true');
      expect(screen.getByText('Comment 15')).toBeInTheDocument();
    });
    expect(screen.queryByText('Comment 01')).not.toBeInTheDocument();

    tab15.focus();
    await userEvent.keyboard('{ArrowRight}');
    await waitFor(() => {
      expect(screen.getByRole('tab', { name: /User 16/ })).toHaveAttribute(
        'aria-selected',
        'true',
      );
      expect(screen.getByText('Comment 16')).toBeInTheDocument();
    });

    await userEvent.keyboard('{ArrowLeft}');
    await waitFor(() => {
      expect(screen.getByRole('tab', { name: /User 15/ })).toHaveAttribute(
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
      expect(screen.getByRole('tab', { name: /User 35/ })).toHaveAttribute(
        'aria-selected',
        'true',
      );
    });
    expect(screen.getByText('Comment 35')).toBeInTheDocument();

    const carouselRegion =
      tablist.closest('[aria-roledescription="carousel"]') ?? tablist;
    for (let index = 0; index < 100; index += 1) {
      fireEvent.pointerDown(carouselRegion, {
        clientX: 200 + index,
        clientY: 10,
        pointerId: 1,
      });
      fireEvent.pointerMove(carouselRegion, {
        clientX: 150 - index,
        clientY: 10,
        pointerId: 1,
      });
      fireEvent.pointerUp(carouselRegion, {
        clientX: 120,
        clientY: 10,
        pointerId: 1,
      });
    }
    expect(mocks.ipc.removeTimelogUser).not.toHaveBeenCalled();
    expect(screen.getAllByRole('tab')).toHaveLength(35);
  });

  it('deletes personnel only through an explicit delete button + confirm, without touching mappings or CSV files, and shows them again after re-import', async () => {
    await renderTimelogPage(viewWithBothFiles);

    const activeTab = await screen.findByRole('tab', { name: /Trần Văn A/ });
    expect(activeTab).toHaveAttribute('aria-selected', 'true');

    // Deleting a non-active user must not select that tab (stopPropagation).
    await userEvent.click(
      screen.getByRole('button', { name: /xóa.*Nguyễn Thị B/i }),
    );
    const nonActiveDialog = await screen.findByRole('dialog');
    expect(nonActiveDialog).toHaveTextContent('Nguyễn Thị B');
    await userEvent.click(
      within(nonActiveDialog).getByRole('button', {
        name: UI_MESSAGES.cancel,
      }),
    );
    expect(mocks.ipc.removeTimelogUser).not.toHaveBeenCalled();
    expect(
      screen.getByRole('tab', { name: /Trần Văn A/ }),
    ).toHaveAttribute('aria-selected', 'true');

    // Cancel deleting the active user leaves everything untouched.
    await userEvent.click(
      screen.getByRole('button', { name: /xóa.*Trần Văn A/i }),
    );
    const cancelDialog = await screen.findByRole('dialog');
    expect(cancelDialog).toHaveTextContent('Trần Văn A');
    await userEvent.click(
      within(cancelDialog).getByRole('button', {
        name: UI_MESSAGES.cancel,
      }),
    );
    expect(mocks.ipc.removeTimelogUser).not.toHaveBeenCalled();
    expect(screen.getByRole('tab', { name: /Trần Văn A/ })).toHaveAttribute(
      'aria-selected',
      'true',
    );

    const viewAfterUserRemoval: TimelogSessionView = {
      files: [fileMulti, fileInvalid],
      warnings: [warningInvalidHours],
      summaries: [summaryNguyen],
    };
    mocks.ipc.removeTimelogUser.mockResolvedValueOnce(viewAfterUserRemoval);
    await userEvent.click(
      screen.getByRole('button', { name: /xóa.*Trần Văn A/i }),
    );
    await confirmOpenDialog();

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
    expect(await screen.findByText('Phát triển báo cáo')).toBeInTheDocument();
    expect(screen.queryByText('Phát triển API')).not.toBeInTheDocument();

    // Removing a session user never edits Settings mappings or deletes CSV files.
    expect(mocks.ipc.saveEmployeeMappings).not.toHaveBeenCalled();
    expect(mocks.ipc.removeTimelogFile).not.toHaveBeenCalled();
    expect(mocks.ipc.clearTimelogFiles).not.toHaveBeenCalled();

    // Re-importing the CSV brings the user back from disk.
    await importViaDialog(
      ['C:/data/timelog_multi_users.csv'],
      viewWithBothFiles,
    );
    await waitFor(() => {
      expect(
        screen.getByRole('tab', { name: /Trần Văn A/ }),
      ).toBeInTheDocument();
    });
  });

  it('validates the date range and blocks Export with clear field errors', async () => {
    await renderTimelogPage(viewWithBothFiles);
    await screen.findByRole('tab', { name: /Trần Văn A/ });
    const { start, end } = getDateInputs();

    fireEvent.change(start, { target: { value: '' } });
    await waitFor(() => {
      expect(start).toHaveAttribute('aria-invalid', 'true');
    });
    const startDescribedBy = start.getAttribute('aria-describedby');
    expect(startDescribedBy).toBeTruthy();
    for (const id of startDescribedBy!.split(/\s+/)) {
      expect(document.getElementById(id)?.textContent?.trim().length).toBeGreaterThan(0);
    }
    if (!(getExportButton() as HTMLButtonElement).disabled) {
      await userEvent.click(getExportButton());
    }
    expect(mocks.ipc.previewReportCalendar).not.toHaveBeenCalled();
    expect(mocks.ipc.exportExcelReport).not.toHaveBeenCalled();

    fireEvent.change(start, { target: { value: '2026-12-20' } });
    fireEvent.change(end, { target: { value: '2026-12-14' } });
    await waitFor(() => {
      const rangeError = screen
        .getAllByRole('alert')
        .find((element) => /ngày|khoảng ngày/i.test(element.textContent ?? ''));
      expect(rangeError).toBeDefined();
    });
    if (!(getExportButton() as HTMLButtonElement).disabled) {
      await userEvent.click(getExportButton());
    }
    expect(mocks.ipc.previewReportCalendar).not.toHaveBeenCalled();
    expect(mocks.ipc.exportExcelReport).not.toHaveBeenCalled();

    // A nonexistent calendar date cannot be accepted by the date input.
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
      expect(getExportButton()).toBeEnabled();
    });
  });

  it('shows empty, error and warning states with icon/text and supports keyboard operation of the toolbar', async () => {
    const first = await renderTimelogPage();
    expect(screen.getByText(UI_MESSAGES.timelogEmptyDescription)).toBeInTheDocument();
    const emptyCard = screen
      .getByText(UI_MESSAGES.timelogEmptyDescription)
      .closest('[role="status"]');
    expect(emptyCard?.querySelector('svg')).not.toBeNull();
    first.unmount();

    mocks.openDialog.mockResolvedValueOnce(['C:/data/broken.csv']);
    mocks.ipc.importTimelogFiles.mockRejectedValueOnce({
      code: 'CSV_READ_FAILED',
      message: 'raw backend error',
    });
    const second = await renderTimelogPage();
    await userEvent.click(screen.getByRole('button', { name: /chọn.*csv/i }));
    const errorMessage = await screen.findByText(
      'Không thể đọc tệp CSV. Vui lòng kiểm tra tệp và thử lại.',
    );
    const errorAlert = errorMessage.closest('[role="alert"]');
    expect(errorAlert).not.toBeNull();
    expect(errorAlert?.querySelector('svg')).not.toBeNull();
    await userEvent.click(
      within(errorAlert as HTMLElement).getByRole('button', {
        name: UI_MESSAGES.dismiss,
      }),
    );
    await waitFor(() => {
      expect(
        screen.queryByText(
          'Không thể đọc tệp CSV. Vui lòng kiểm tra tệp và thử lại.',
        ),
      ).not.toBeInTheDocument();
    });
    second.unmount();

    // Loaded files/warnings/toolbar remain fully keyboard-operable.
    mocks.ipc.exportExcelReport.mockResolvedValueOnce({
      outputPath: 'C:/output/report.xlsx',
      fileName: 'report.xlsx',
      sheetNames: [],
      employeesExported: 2,
      recalculatedCells: 0,
      warnings: [],
    });
    await renderTimelogPage(viewWithBothFiles);
    await screen.findByRole('tab', { name: /Trần Văn A/ });
    const warningAlert = screen
      .getByText('Giá trị giờ trong dòng không hợp lệ.')
      .closest('[role="alert"]');
    expect(warningAlert?.querySelector('svg')).not.toBeNull();

    const chooseButton = screen.getByRole('button', { name: /chọn.*csv/i });
    chooseButton.focus();
    const user = userEvent.setup();
    await user.tab();
    expect(getDateInputs().start).toHaveFocus();
    await user.tab();
    expect(getDateInputs().end).toHaveFocus();
    await user.tab();
    expect(getExportButton()).toHaveFocus();
    mocks.openDialog.mockResolvedValueOnce('C:/output');
    await user.keyboard('{Enter}');
    await waitFor(() => {
      expect(mocks.ipc.exportExcelReport).toHaveBeenCalledTimes(1);
    });
  });

  it('displays a loading state and prevents duplicate actions while CSV import is pending', async () => {
    await renderTimelogPage();
    let resolveImport: (value: TimelogSessionView) => void = () => {};
    mocks.openDialog.mockResolvedValueOnce([
      'C:/data/timelog_multi_users.csv',
    ]);
    mocks.ipc.importTimelogFiles.mockReturnValueOnce(
      new Promise<TimelogSessionView>((resolve) => {
        resolveImport = resolve;
      }),
    );

    const chooseButton = screen.getByRole('button', { name: /chọn.*csv/i });
    await userEvent.click(chooseButton);

    expect(
      await screen.findByText(UI_MESSAGES.loading, { exact: false }),
    ).toBeInTheDocument();
    expect(chooseButton).toBeDisabled();
    expect(getExportButton()).toBeDisabled();

    await act(async () => {
      resolveImport(viewWithBothFiles);
    });
    await waitFor(() => {
      expect(screen.getByText('timelog_multi_users.csv')).toBeInTheDocument();
    });
    expect(chooseButton).toBeEnabled();
  });
});
