import { createHashRouter, Navigate, type RouteObject } from 'react-router-dom';
import { DEFAULT_ROUTE_PATH, getRoutePath } from '@/constants/routes';
import EmployeesPage from '@/pages/EmployeesPage';
import ExportPage from '@/pages/ExportPage';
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
        path: getRoutePath('employees'),
        element: <EmployeesPage />,
      },
      {
        path: getRoutePath('export'),
        element: <ExportPage />,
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
