import { useState } from 'react';
import { APP_ROUTES, DEFAULT_ROUTE } from '@/constants/routes';
import { APP_TITLE } from '@/constants/ui';
import type { UiTabId } from '@/models/ui';
import EmployeesPage from '@/pages/EmployeesPage';
import ExportPage from '@/pages/ExportPage';
import TimelogPage from '@/pages/TimelogPage';

function renderPage(tab: UiTabId) {
  switch (tab) {
    case 'timelog':
      return <TimelogPage />;
    case 'employees':
      return <EmployeesPage />;
    case 'export':
      return <ExportPage />;
  }
}

export default function App() {
  const [activeTab, setActiveTab] = useState<UiTabId>(DEFAULT_ROUTE);

  return (
    <main className="app-shell">
      <header className="app-header">
        <h1>{APP_TITLE}</h1>
        <nav className="app-tabs" role="tablist" aria-label={APP_TITLE}>
          {APP_ROUTES.map((route) => (
            <button
              key={route.id}
              type="button"
              role="tab"
              id={`tab-${route.id}`}
              aria-controls={`panel-${route.id}`}
              aria-selected={activeTab === route.id}
              className={`app-tab ${activeTab === route.id ? 'app-tab-active' : ''}`.trim()}
              onClick={() => setActiveTab(route.id)}
            >
              {route.label}
            </button>
          ))}
        </nav>
      </header>
      <div
        className="app-content"
        role="tabpanel"
        id={`panel-${activeTab}`}
        aria-labelledby={`tab-${activeTab}`}
      >
        {renderPage(activeTab)}
      </div>
    </main>
  );
}
