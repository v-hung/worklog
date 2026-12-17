import type { UiTabId } from '@/models/ui';

export interface AppRoute {
  id: UiTabId;
  label: string;
}

export const APP_ROUTES: readonly AppRoute[] = [
  { id: 'timelog', label: 'Timelog' },
  { id: 'employees', label: 'Nhân sự' },
  { id: 'export', label: 'Xuất báo cáo' },
];

export const DEFAULT_ROUTE: UiTabId = 'timelog';
