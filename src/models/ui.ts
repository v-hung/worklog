/**
 * View-model thuần UI (không chứa luật nghiệp vụ).
 * Các kiểu dữ liệu nghiệp vụ được sinh tự động từ Rust vào `src/models/generated/bindings.ts`.
 */
export type UiTabId = 'timelog' | 'settings';

export type SettingsTabId = 'mapping' | 'holidays';

export interface DateRange {
  start: string;
  end: string;
}

export interface PersonnelTab {
  user: string;
  active: boolean;
}

export type UiNoticeLevel = 'info' | 'success' | 'warning' | 'error';

export interface UiNotice {
  level: UiNoticeLevel;
  message: string;
}

export interface UiAsyncState {
  loading: boolean;
  error: string | null;
}

export interface UiSelectOption<T extends string = string> {
  value: T;
  label: string;
  disabled?: boolean;
}
