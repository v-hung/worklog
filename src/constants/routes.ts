import type { UiTabId } from '@/models/ui';

export interface AppRoute {
  id: UiTabId;
  label: string;
  path: string;
}

export const APP_ROUTES: readonly AppRoute[] = [
  { id: 'timelog', label: 'Timelog', path: '/timelog' },
  { id: 'employees', label: 'Nhân sự', path: '/employees' },
  { id: 'export', label: 'Xuất báo cáo', path: '/export' },
];

export const DEFAULT_ROUTE: UiTabId = 'timelog';

export const DEFAULT_ROUTE_PATH = '/timelog';

export function isUiTabId(value: string): value is UiTabId {
  return APP_ROUTES.some((route) => route.id === value);
}

export function getRouteLabel(id: UiTabId): string {
  return APP_ROUTES.find((route) => route.id === id)?.label ?? '';
}

export function getRoutePath(id: UiTabId): string {
  return APP_ROUTES.find((route) => route.id === id)?.path ?? DEFAULT_ROUTE_PATH;
}
