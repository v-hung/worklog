import { EmptyState } from '@/components/common/EmptyState';
import { UI_MESSAGES } from '@/constants/ui';

export default function TimelogPage() {
  return (
    <section className="page" aria-labelledby="timelog-page-title">
      <header className="page-header">
        <h2 id="timelog-page-title">{UI_MESSAGES.timelogPageTitle}</h2>
      </header>
      <EmptyState
        title={UI_MESSAGES.timelogPageTitle}
        description={UI_MESSAGES.timelogPagePlaceholder}
      />
    </section>
  );
}
