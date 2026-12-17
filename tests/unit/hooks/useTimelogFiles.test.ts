import { act, renderHook, waitFor } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { APP_ERROR_MESSAGES } from '@/constants/ui';
import type {
  DailyUserSummary,
  FileEntry,
  RowWarning,
} from '@/models/generated/bindings';

const ipcMocks = vi.hoisted(() => ({
  importTimelogFiles: vi.fn(),
  removeTimelogFile: vi.fn(),
  clearTimelogFiles: vi.fn(),
  getTimelogSession: vi.fn(),
  removeTimelogUser: vi.fn(),
}));

vi.mock('@/services/ipc', () => ipcMocks);

import { useTimelogFiles } from '@/hooks/useTimelogFiles';

type TimelogSessionView = {
  files: FileEntry[];
  warnings: RowWarning[];
  summaries: DailyUserSummary[];
};

const fileEntry: FileEntry = {
  id: 'file-1',
  fileName: 'timelog_multi_users.csv',
  path: 'C:/tmp/timelog_multi_users.csv',
  loadedOrder: 0,
  rowCount: 3,
  validRowCount: 2,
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
  comments: ['Phát triển API', 'Hỗ trợ review'],
};

const viewWithFile: TimelogSessionView = {
  files: [fileEntry],
  warnings: [warning],
  summaries: [summary],
};

const summaryOther: DailyUserSummary = {
  user: 'Nguyễn Thị B',
  date: '2026-12-18',
  mainWorkHours: 7.25,
  supportHours: 0,
  waitingHours: 0,
  overtimeHours: 0,
  totalHours: 7.25,
  comments: ['Phát triển báo cáo'],
};

const viewWithTwoUsers: TimelogSessionView = {
  files: [fileEntry],
  warnings: [warning],
  summaries: [summary, summaryOther],
};

const viewAfterRemoveUser: TimelogSessionView = {
  files: [fileEntry],
  warnings: [warning],
  summaries: [summaryOther],
};

const emptyView: TimelogSessionView = {
  files: [],
  warnings: [],
  summaries: [],
};

describe('hooks/useTimelogFiles', () => {
  beforeEach(() => {
    ipcMocks.importTimelogFiles.mockReset();
    ipcMocks.removeTimelogFile.mockReset();
    ipcMocks.clearTimelogFiles.mockReset();
    ipcMocks.getTimelogSession.mockReset();
    ipcMocks.removeTimelogUser.mockReset();
  });

  it('starts with empty files, warnings, summaries and no error', () => {
    const { result } = renderHook(() => useTimelogFiles());

    expect(result.current.files).toEqual([]);
    expect(result.current.warnings).toEqual([]);
    expect(result.current.summaries).toEqual([]);
    expect(result.current.error).toBeNull();
    expect(result.current.loading).toBe(false);
  });

  it('imports paths, updates files/summaries/warnings and preserves warning code/message', async () => {
    let resolveImport: (value: TimelogSessionView) => void = () => {};
    ipcMocks.importTimelogFiles.mockReturnValue(
      new Promise<TimelogSessionView>((resolve) => {
        resolveImport = resolve;
      }),
    );

    const { result } = renderHook(() => useTimelogFiles());

    let pending: Promise<unknown> = Promise.resolve();
    act(() => {
      pending = result.current.importPaths([
        'C:/tmp/timelog_multi_users.csv',
        'C:/tmp/timelog_invalid_rows.csv',
      ]);
    });

    expect(result.current.loading).toBe(true);
    expect(ipcMocks.importTimelogFiles).toHaveBeenCalledWith([
      'C:/tmp/timelog_multi_users.csv',
      'C:/tmp/timelog_invalid_rows.csv',
    ]);

    await act(async () => {
      resolveImport(viewWithFile);
      await pending;
    });

    expect(result.current.loading).toBe(false);
    expect(result.current.error).toBeNull();
    expect(result.current.files).toEqual([fileEntry]);
    expect(result.current.summaries).toEqual([summary]);
    expect(result.current.warnings).toHaveLength(1);
    expect(result.current.warnings[0].code).toBe('CSV_INVALID_HOURS');
    expect(result.current.warnings[0].message).toBe(
      'Giá trị giờ trong dòng không hợp lệ.',
    );
    expect(result.current.warnings[0].fileName).toBe('timelog_multi_users.csv');
    expect(result.current.warnings[0].line).toBe(3);
  });

  it('removes a file and replaces state with the returned snapshot', async () => {
    ipcMocks.importTimelogFiles.mockResolvedValue(viewWithFile);
    ipcMocks.removeTimelogFile.mockResolvedValue(emptyView);

    const { result } = renderHook(() => useTimelogFiles());
    await act(async () => {
      await result.current.importPaths(['C:/tmp/timelog_multi_users.csv']);
    });
    expect(result.current.files).toHaveLength(1);

    await act(async () => {
      await result.current.removeFile('file-1');
    });

    expect(ipcMocks.removeTimelogFile).toHaveBeenCalledWith('file-1');
    expect(result.current.files).toEqual([]);
    expect(result.current.warnings).toEqual([]);
    expect(result.current.summaries).toEqual([]);
    expect(result.current.error).toBeNull();
    expect(result.current.loading).toBe(false);
  });

  it('clears all files and resets state', async () => {
    ipcMocks.importTimelogFiles.mockResolvedValue(viewWithFile);
    ipcMocks.clearTimelogFiles.mockResolvedValue(emptyView);

    const { result } = renderHook(() => useTimelogFiles());
    await act(async () => {
      await result.current.importPaths(['C:/tmp/timelog_multi_users.csv']);
    });

    await act(async () => {
      await result.current.clearFiles();
    });

    expect(ipcMocks.clearTimelogFiles).toHaveBeenCalledTimes(1);
    expect(result.current.files).toEqual([]);
    expect(result.current.warnings).toEqual([]);
    expect(result.current.summaries).toEqual([]);
    expect(result.current.loading).toBe(false);
    expect(result.current.error).toBeNull();
  });

  it('maps IPC AppError failures to a user-facing message and keeps prior data intact', async () => {
    ipcMocks.importTimelogFiles.mockResolvedValueOnce(viewWithFile);
    ipcMocks.removeTimelogFile.mockRejectedValueOnce({
      code: 'FILE_NOT_FOUND',
      message: 'backend raw message',
    });

    const { result } = renderHook(() => useTimelogFiles());
    await act(async () => {
      await result.current.importPaths(['C:/tmp/timelog_multi_users.csv']);
    });

    await act(async () => {
      await result.current.removeFile('missing-id');
    });

    await waitFor(() => {
      expect(result.current.loading).toBe(false);
    });
    expect(result.current.error).toBe(APP_ERROR_MESSAGES.FILE_NOT_FOUND);
    expect(result.current.files).toEqual([fileEntry]);
    expect(result.current.summaries).toEqual([summary]);
    expect(result.current.warnings).toEqual([warning]);
  });

  it('maps a failed import to an error message and leaves the session empty', async () => {
    ipcMocks.importTimelogFiles.mockRejectedValueOnce(
      new Error('Network is unreachable'),
    );

    const { result } = renderHook(() => useTimelogFiles());

    await act(async () => {
      await result.current.importPaths(['C:/tmp/missing.csv']);
    });

    expect(result.current.error).toBe('Network is unreachable');
    expect(result.current.files).toEqual([]);
    expect(result.current.warnings).toEqual([]);
    expect(result.current.summaries).toEqual([]);
    expect(result.current.loading).toBe(false);
  });

  it('removes one personnel from the current session via IPC and replaces state with the returned snapshot', async () => {
    ipcMocks.importTimelogFiles.mockResolvedValueOnce(viewWithTwoUsers);
    ipcMocks.removeTimelogUser.mockResolvedValueOnce(viewAfterRemoveUser);

    const { result } = renderHook(() => useTimelogFiles());
    await act(async () => {
      await result.current.importPaths(['C:/tmp/timelog_multi_users.csv']);
    });
    expect(result.current.summaries).toHaveLength(2);

    await act(async () => {
      await result.current.removeUser('Trần Văn A');
    });

    expect(ipcMocks.removeTimelogUser).toHaveBeenCalledWith('Trần Văn A');
    expect(result.current.files).toEqual([fileEntry]);
    expect(result.current.warnings).toEqual([warning]);
    expect(result.current.summaries).toEqual([summaryOther]);
    expect(result.current.error).toBeNull();
    expect(result.current.loading).toBe(false);
  });

  it('keeps the previous session list intact when removeUser fails', async () => {
    ipcMocks.importTimelogFiles.mockResolvedValueOnce(viewWithTwoUsers);
    ipcMocks.removeTimelogUser.mockRejectedValueOnce({
      code: 'INTERNAL_ERROR',
      message: 'backend raw message',
    });

    const { result } = renderHook(() => useTimelogFiles());
    await act(async () => {
      await result.current.importPaths(['C:/tmp/timelog_multi_users.csv']);
    });

    await act(async () => {
      await result.current.removeUser('Trần Văn A');
    });

    await waitFor(() => {
      expect(result.current.loading).toBe(false);
    });
    expect(result.current.error).toBe(APP_ERROR_MESSAGES.INTERNAL_ERROR);
    expect(result.current.files).toEqual([fileEntry]);
    expect(result.current.warnings).toEqual([warning]);
    expect(result.current.summaries).toEqual([summary, summaryOther]);
  });
});
