import { useCallback, useRef, useState } from 'react';
import { getErrorMessage } from '@/services/errorMapper';

export interface UseTauriCommandResult<TArgs extends unknown[], TResult> {
  loading: boolean;
  error: string | null;
  clearError: () => void;
  execute: (...args: TArgs) => Promise<TResult | undefined>;
}

/**
 * Wrapper loading/error dùng chung cho các lệnh Tauri IPC.
 */
export function useTauriCommand<TArgs extends unknown[], TResult>(
  command: (...args: TArgs) => Promise<TResult>,
): UseTauriCommandResult<TArgs, TResult> {
  const commandRef = useRef(command);
  commandRef.current = command;

  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const clearError = useCallback(() => {
    setError(null);
  }, []);

  const execute = useCallback(
    async (...args: TArgs): Promise<TResult | undefined> => {
      setLoading(true);
      setError(null);
      try {
        return await commandRef.current(...args);
      } catch (caught) {
        setError(getErrorMessage(caught));
        return undefined;
      } finally {
        setLoading(false);
      }
    },
    [],
  );

  return { loading, error, clearError, execute };
}
