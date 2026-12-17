import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useState,
  type ReactNode,
} from 'react';
import type { DailyUserSummary } from '@/models/generated/bindings';
import type { DateRange } from '@/models/ui';
import {
  useTimelogFiles,
  type UseTimelogFilesResult,
} from '@/hooks/useTimelogFiles';

export type TimelogSessionContextValue = UseTimelogFilesResult & {
  dateRange: DateRange;
  selectedUser: string | null;
  setDateRange: (range: DateRange) => void;
  setSelectedUser: (user: string | null) => void;
};

function collectUsers(summaries: DailyUserSummary[]): string[] {
  const seen = new Set<string>();
  const users: string[] = [];
  for (const summary of summaries) {
    if (!seen.has(summary.user)) {
      seen.add(summary.user);
      users.push(summary.user);
    }
  }
  return users;
}

function initialDateRange(): DateRange {
  const now = new Date();
  const year = now.getFullYear();
  const month = now.getMonth() + 1;
  const days = new Date(Date.UTC(year, month, 0)).getUTCDate();
  const pad = (value: number) => String(value).padStart(2, '0');
  return {
    start: `${year}-${pad(month)}-01`,
    end: `${year}-${pad(month)}-${pad(days)}`,
  };
}

function useTimelogSessionValue(): TimelogSessionContextValue {
  const session = useTimelogFiles();
  const [dateRange, setDateRangeState] = useState<DateRange>(initialDateRange);
  const [selectedUserState, setSelectedUserState] = useState<string | null>(
    null,
  );

  const users = useMemo(
    () => collectUsers(session.summaries),
    [session.summaries],
  );

  // Keep the active personnel valid when summaries change (file/user removal).
  const selectedUser =
    selectedUserState !== null && users.includes(selectedUserState)
      ? selectedUserState
      : (users[0] ?? null);

  useEffect(() => {
    setSelectedUserState((current) =>
      current === selectedUser ? current : selectedUser,
    );
  }, [selectedUser]);

  const setDateRange = useCallback((range: DateRange) => {
    setDateRangeState(range);
  }, []);

  const setSelectedUser = useCallback((user: string | null) => {
    setSelectedUserState(user);
  }, []);

  return {
    ...session,
    dateRange,
    selectedUser,
    setDateRange,
    setSelectedUser,
  };
}

const TimelogSessionContext = createContext<TimelogSessionContextValue | null>(
  null,
);

export interface TimelogSessionProviderProps {
  children: ReactNode;
  /** Cho phép tắt rehydrate khi render độc lập trong unit test. */
  rehydrate?: boolean;
}

/**
 * Giữ state phiên CSV (files/warnings/summaries) và state UI phiên
 * (dateRange/selectedUser) ở cấp ứng dụng để không mất dữ liệu khi chuyển
 * trang, đồng thời đồng bộ lại từ backend SessionStore một lần.
 */
export function TimelogSessionProvider({
  children,
  rehydrate = true,
}: TimelogSessionProviderProps) {
  const session = useTimelogSessionValue();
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
 * Trả về state phiên dùng chung. Khi component được render độc lập
 * (không có provider), hook tự tạo state cục bộ để tiện cho test/đơn lẻ.
 */
export function useTimelogSession(): TimelogSessionContextValue {
  const context = useContext(TimelogSessionContext);
  const fallback = useTimelogSessionValue();
  return context ?? fallback;
}
