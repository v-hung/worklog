import { EmptyState } from '@/components/common/EmptyState';
import { UI_MESSAGES } from '@/constants/ui';

export default function EmployeesPage() {
  return (
    <section className="page" aria-labelledby="employees-page-title">
      <header className="page-header">
        <h2 id="employees-page-title">{UI_MESSAGES.employeesPageTitle}</h2>
      </header>
      <EmptyState
        title={UI_MESSAGES.employeesPageTitle}
        description={UI_MESSAGES.employeesPagePlaceholder}
      />
    </section>
  );
}
