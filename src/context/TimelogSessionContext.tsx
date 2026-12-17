import {
  createContext,
  useContext,
  useEffect,
  type ReactNode,
} from 'react';
import {
  useTimelogFiles,
  type UseTimelogFilesResult,
} from '@/hooks/useTimelogFiles';

export type TimelogSessionContextValue = UseTimelogFilesResult;

const TimelogSessionContext = createContext<TimelogSessionContextValue | null>(
  null,
);

export interface TimelogSessionProviderProps {
  children: ReactNode;
  /** Cho phép tắt rehydrate khi render độc lập trong unit test. */
  rehydrate?: boolean;
}

/**
 * Giữ state phiên CSV (files/warnings/summaries) ở cấp ứng dụng để không mất
 * dữ liệu khi chuyển trang, đồng thời đồng bộ lại từ backend SessionStore.
 */
export function TimelogSessionProvider({
  children,
  rehydrate = true,
}: TimelogSessionProviderProps) {
  const session = useTimelogFiles();
  const { refreshSession } = session;

  useEffect(() => {
    if (!rehydrate) {
      return;
    }
    void refreshSession();
  }, [rehydrate, refreshSession]);

  return (
    <TimelogSessionContext.Provider value={session}>
      {children}
    </TimelogSessionContext.Provider>
  );
}

/**
 * Trả về state phiên CSV dùng chung. Khi component được render độc lập
 * (không có provider), hook tự tạo state cục bộ để tiện cho test/đơn lẻ.
 */
export function useTimelogSession(): TimelogSessionContextValue {
  const context = useContext(TimelogSessionContext);
  const fallback = useTimelogFiles();
  return context ?? fallback;
}
