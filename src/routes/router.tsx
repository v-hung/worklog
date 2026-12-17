import { createHashRouter, Navigate, type RouteObject } from 'react-router-dom';
import {
  DEFAULT_ROUTE_PATH,
  LEGACY_REDIRECTS,
  getRoutePath,
  getSettingsTabPath,
} from '@/constants/routes';
import { HolidaySettingsPanel } from '@/components/settings/HolidaySettingsPanel';
import { MappingSettingsPanel } from '@/components/settings/MappingSettingsPanel';
import SettingsPage from '@/pages/SettingsPage';
import TimelogPage from '@/pages/TimelogPage';
import AppLayout from '@/routes/AppLayout';

export const appRoutes: RouteObject[] = [
  {
    path: '/',
    element: <AppLayout />,
    children: [
      { index: true, element: <Navigate to={DEFAULT_ROUTE_PATH} replace /> },
      {
        path: getRoutePath('timelog'),
        element: <TimelogPage />,
      },
      {
        path: getRoutePath('settings'),
        element: <SettingsPage />,
        children: [
          {
            index: true,
            element: (
              <Navigate to={getSettingsTabPath('mapping')} replace />
            ),
          },
          {
            path: 'mapping',
            element: <MappingSettingsPanel />,
          },
          {
            path: 'holidays',
            element: <HolidaySettingsPanel />,
          },
        ],
      },
      {
        path: 'employees',
        element: <Navigate to={LEGACY_REDIRECTS['/employees']} replace />,
      },
      {
        path: 'export',
        element: <Navigate to={LEGACY_REDIRECTS['/export']} replace />,
      },
      {
        path: '*',
        element: <Navigate to={DEFAULT_ROUTE_PATH} replace />,
      },
    ],
  },
];

/**
 * Hash router phù hợp Tauri WebView (không cần server fallback cho đường dẫn sâu).
 */
export function createAppRouter() {
  return createHashRouter(appRoutes);
}
