import { act, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter, Route, Routes } from 'react-router-dom';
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
  comments: ['Phát triển API', 'Hỗ trợ review'],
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

function getButtonByText(pattern: RegExp): HTMLElement {
  const buttons = screen.getAllByRole('button');
  const match = buttons.find((button) => pattern.test(button.textContent ?? ''));
  if (!match) {
    throw new Error(
      `No button matching ${pattern}; available: ${buttons
        .map((button) => button.textContent)
        .join(', ')}`,
    );
  }
  return match;
}

async function renderTimelogPage() {
  const view = render(
    <TimelogSessionProvider>
      <MemoryRouter initialEntries={['/timelog']}>
        <Routes>
          <Route path="/timelog" element={<TimelogPage />} />
        </Routes>
      </MemoryRouter>
    </TimelogSessionProvider>,
  );
  const chooseButton = await screen.findByRole('button', {
    name: /chọn|thêm|nạp/i,
  });
  await waitFor(() => expect(chooseButton).toBeEnabled());
  return view;
}

async function confirmDialogIfPresent() {
  const dialog = await screen.findByRole('dialog');
  const confirmButton = within(dialog).getByRole('button', {
    name: /xóa|đồng ý|xác nhận/i,
  });
  await userEvent.click(confirmButton);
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
  });

  it('selects multiple CSV files via dialog and renders files, summary and warnings', async () => {
    const firstPath = 'C:/data/timelog_multi_users.csv';
    const secondPath = 'C:/data/timelog_invalid_rows.csv';
    mocks.openDialog.mockResolvedValueOnce([firstPath, secondPath]);
    mocks.ipc.importTimelogFiles.mockResolvedValueOnce(viewWithBothFiles);

    await renderTimelogPage();

    await userEvent.click(getButtonByText(/chọn|thêm|nạp/i));

    await waitFor(() => {
      expect(mocks.ipc.importTimelogFiles).toHaveBeenCalledWith([
        firstPath,
        secondPath,
      ]);
    });

    expect(await screen.findByText('timelog_multi_users.csv')).toBeInTheDocument();
    expect(screen.getByText('timelog_invalid_rows.csv')).toBeInTheDocument();

    // Summary table updates with all returned rows/comments.
    expect(await screen.findByText('Trần Văn A')).toBeInTheDocument();
    expect(screen.getByText('Nguyễn Thị B')).toBeInTheDocument();
    expect(screen.getByText(/Phát triển API/)).toBeInTheDocument();
    expect(screen.getByText(/Phát triển báo cáo/)).toBeInTheDocument();

    // Warnings show file, line and message.
    expect(
      screen.getByText('Giá trị giờ trong dòng không hợp lệ.'),
    ).toBeInTheDocument();
    expect(screen.getByText(/Dòng\s*3/i)).toBeInTheDocument();
    expect(screen.getAllByText(/timelog_invalid_rows\.csv/).length).toBeGreaterThan(
      1,
    );
  });

  it('accepts multiple paths from the Tauri drag-drop event', async () => {
    const dragPaths = [
      'C:/data/timelog_multi_users.csv',
      'C:/data/timelog_invalid_rows.csv',
    ];
    mocks.ipc.importTimelogFiles.mockResolvedValueOnce(viewWithBothFiles);

    await renderTimelogPage();

    await waitFor(() => {
      expect(
        mocks.listen.mock.calls.some(([eventName]) =>
          String(eventName).toLowerCase().includes('drag-drop'),
        ),
      ).toBe(true);
    });

    const dragCall = mocks.listen.mock.calls.find(([eventName]) =>
      String(eventName).toLowerCase().includes('drag-drop'),
    );
    expect(dragCall).toBeDefined();
    const handler = dragCall![1] as (event: unknown) => void;

    await act(async () => {
      handler({
        event: 'tauri://drag-drop',
        id: 1,
        payload: { paths: dragPaths, position: { x: 10, y: 20 } },
      });
    });

    await waitFor(() => {
      expect(mocks.ipc.importTimelogFiles).toHaveBeenCalledWith(dragPaths);
    });
    expect(await screen.findByText('timelog_multi_users.csv')).toBeInTheDocument();
    expect(screen.getByText('timelog_invalid_rows.csv')).toBeInTheDocument();
    expect(await screen.findByText('Trần Văn A')).toBeInTheDocument();
  });

  it('removes one file with confirmation, recomputes, then clears all files', async () => {
    mocks.openDialog.mockResolvedValueOnce([
      'C:/data/timelog_multi_users.csv',
      'C:/data/timelog_invalid_rows.csv',
    ]);
    mocks.ipc.importTimelogFiles.mockResolvedValueOnce(viewWithBothFiles);
    mocks.ipc.removeTimelogFile.mockResolvedValueOnce(viewAfterRemoveInvalid);
    mocks.ipc.clearTimelogFiles.mockResolvedValueOnce(emptyView);

    await renderTimelogPage();

    await userEvent.click(getButtonByText(/chọn|thêm|nạp/i));
    await waitFor(() => {
      expect(mocks.ipc.importTimelogFiles).toHaveBeenCalled();
    });
    expect(await screen.findByText('Nguyễn Thị B')).toBeInTheDocument();

    const removeButton = screen.getByRole('button', {
      name: /xóa.*timelog_invalid_rows\.csv/i,
    });
    await userEvent.click(removeButton);
    await confirmDialogIfPresent();

    await waitFor(() => {
      expect(mocks.ipc.removeTimelogFile).toHaveBeenCalledWith('file-2');
    });
    await waitFor(() => {
      expect(screen.queryByText('timelog_invalid_rows.csv')).not.toBeInTheDocument();
    });
    expect(screen.queryByText('Nguyễn Thị B')).not.toBeInTheDocument();
    expect(screen.queryByText(/Giá trị giờ trong dòng không hợp lệ/)).not.toBeInTheDocument();
    expect(screen.getByText('Trần Văn A')).toBeInTheDocument();
    expect(screen.getByText(/Phát triển API/)).toBeInTheDocument();

    await userEvent.click(getButtonByText(/xóa tất cả|xóa hết/i));
    await confirmDialogIfPresent();

    await waitFor(() => {
      expect(mocks.ipc.clearTimelogFiles).toHaveBeenCalledTimes(1);
    });
    await waitFor(() => {
      expect(screen.queryByText('timelog_multi_users.csv')).not.toBeInTheDocument();
    });
    expect(screen.queryByText('Trần Văn A')).not.toBeInTheDocument();
    expect(screen.queryByText(/Phát triển API/)).not.toBeInTheDocument();
  });
});
