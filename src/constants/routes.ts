import { SETTINGS_MESSAGES } from '@/constants/settings';
import type { SettingsTabId, UiTabId } from '@/models/ui';

export interface AppRoute {
  id: UiTabId;
  label: string;
  path: string;
}

export interface SettingsTabRoute {
  id: SettingsTabId;
  label: string;
  path: string;
}

export const APP_ROUTES: readonly AppRoute[] = [
  { id: 'timelog', label: 'Timelog', path: '/timelog' },
  { id: 'settings', label: 'Cài đặt', path: '/settings' },
];

export const DEFAULT_ROUTE: UiTabId = 'timelog';

export const DEFAULT_ROUTE_PATH = '/timelog';

export function getSettingsTabPath(id: SettingsTabId): string {
  return id === 'holidays' ? '/settings/holidays' : '/settings/mapping';
}

export const SETTINGS_TABS: readonly SettingsTabRoute[] = [
  {
    id: 'mapping',
    label: SETTINGS_MESSAGES.mappingTab,
    path: getSettingsTabPath('mapping'),
  },
  {
    id: 'holidays',
    label: SETTINGS_MESSAGES.holidaysTab,
    path: getSettingsTabPath('holidays'),
  },
];

export const LEGACY_REDIRECTS = {
  '/employees': getSettingsTabPath('mapping'),
  '/export': DEFAULT_ROUTE_PATH,
} as const;

export function isUiTabId(value: string): value is UiTabId {
  return APP_ROUTES.some((route) => route.id === value);
}

export function isSettingsTabId(value: string): value is SettingsTabId {
  return SETTINGS_TABS.some((tab) => tab.id === value);
}

export function getRouteLabel(id: UiTabId): string {
  return APP_ROUTES.find((route) => route.id === id)?.label ?? '';
}

export function getRoutePath(id: UiTabId): string {
  return APP_ROUTES.find((route) => route.id === id)?.path ?? DEFAULT_ROUTE_PATH;
}
