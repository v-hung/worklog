import { Component, type ErrorInfo, type ReactNode } from 'react';
import { NavLink, Outlet } from 'react-router-dom';
import { ErrorBanner } from '@/components/common/ErrorBanner';
import { buttonVariants } from '@/components/ui/button';
import { APP_ROUTES } from '@/constants/routes';
import { APP_TITLE, UI_MESSAGES } from '@/constants/ui';
import { cn } from '@/lib/utils';

interface ErrorBoundaryProps {
  children: ReactNode;
}

interface ErrorBoundaryState {
  hasError: boolean;
}

/**
 * Error boundary cấp layout để lỗi một trang không làm sập toàn bộ ứng dụng.
 */
export class LayoutErrorBoundary extends Component<
  ErrorBoundaryProps,
  ErrorBoundaryState
> {
  state: ErrorBoundaryState = { hasError: false };

  static getDerivedStateFromError(): ErrorBoundaryState {
    return { hasError: true };
  }

  componentDidCatch(error: Error, info: ErrorInfo): void {
    console.error('Layout render error', error, info.componentStack);
  }

  render(): ReactNode {
    if (this.state.hasError) {
      return (
        <div className="p-6">
          <ErrorBanner message={UI_MESSAGES.layoutErrorDescription} />
        </div>
      );
    }
    return this.props.children;
  }
}

export default function AppLayout() {
  return (
    <LayoutErrorBoundary>
      <div className="app-shell">
        <header className="app-header">
          <h1 className="text-xl font-semibold tracking-tight">{APP_TITLE}</h1>
          <nav className="app-nav" aria-label={UI_MESSAGES.navigationLabel}>
            {APP_ROUTES.map((route) => (
              <NavLink
                key={route.id}
                to={route.path}
                className={({ isActive }) =>
                  cn(
                    buttonVariants({
                      variant: isActive ? 'default' : 'ghost',
                      size: 'sm',
                    }),
                    isActive && 'app-tab-active',
                  )
                }
              >
                {route.label}
              </NavLink>
            ))}
          </nav>
        </header>
        <main className="app-main">
          <Outlet />
        </main>
      </div>
    </LayoutErrorBoundary>
  );
}
