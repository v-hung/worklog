import { useCallback, useState } from 'react';
import type { TimelogSessionView } from '@/models/generated/bindings';
import {
  clearTimelogFiles,
  getTimelogSession,
  importTimelogFiles,
  removeTimelogFile,
  removeTimelogUser,
} from '@/services/ipc';
import { useTauriCommand } from '@/hooks/useTauriCommand';

const EMPTY_VIEW: TimelogSessionView = {
  files: [],
  warnings: [],
  summaries: [],
};

export interface UseTimelogFilesResult {
  files: TimelogSessionView['files'];
  warnings: TimelogSessionView['warnings'];
  summaries: TimelogSessionView['summaries'];
  loading: boolean;
  error: string | null;
  clearError: () => void;
  importPaths: (paths: string[]) => Promise<void>;
  removeFile: (fileId: string) => Promise<void>;
  removeUser: (user: string) => Promise<void>;
  clearFiles: () => Promise<void>;
  refreshSession: () => Promise<void>;
}

export function useTimelogFiles(): UseTimelogFilesResult {
  const [view, setView] = useState<TimelogSessionView>(EMPTY_VIEW);
  const { loading, error, clearError, execute } = useTauriCommand(
    async (operation: () => Promise<TimelogSessionView>) => operation(),
  );

  const importPaths = useCallback(
    async (paths: string[]): Promise<void> => {
      const result = await execute(() => importTimelogFiles(paths));
      if (result) {
        setView(result);
      }
    },
    [execute],
  );

  const removeFile = useCallback(
    async (fileId: string): Promise<void> => {
      const result = await execute(() => removeTimelogFile(fileId));
      if (result) {
        setView(result);
      }
    },
    [execute],
  );

  const removeUser = useCallback(
    async (user: string): Promise<void> => {
      const result = await execute(() => removeTimelogUser(user));
      if (result) {
        setView(result);
      }
    },
    [execute],
  );

  const clearFiles = useCallback(async (): Promise<void> => {
    const result = await execute(() => clearTimelogFiles());
    if (result) {
      setView(result);
    }
  }, [execute]);

  const refreshSession = useCallback(async (): Promise<void> => {
    const result = await execute(() => getTimelogSession());
    if (result) {
      setView(result);
    }
  }, [execute]);

  return {
    files: view.files,
    warnings: view.warnings,
    summaries: view.summaries,
    loading,
    error,
    clearError,
    importPaths,
    removeFile,
    removeUser,
    clearFiles,
    refreshSession,
  };
}
