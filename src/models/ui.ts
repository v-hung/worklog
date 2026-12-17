/**
 * View-model thuần UI (không chứa luật nghiệp vụ).
 * Các kiểu dữ liệu nghiệp vụ được sinh tự động từ Rust vào `src/models/generated/bindings.ts`.
 */
export type UiTabId = 'timelog' | 'employees' | 'export';

export interface UiNotice {
  level: 'info' | 'success' | 'warning' | 'error';
  message: string;
}
