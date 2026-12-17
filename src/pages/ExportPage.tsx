import { EmptyState } from '@/components/common/EmptyState';
import { UI_MESSAGES } from '@/constants/ui';

export default function ExportPage() {
  return (
    <section className="page" aria-labelledby="export-page-title">
      <header className="page-header">
        <h2 id="export-page-title">{UI_MESSAGES.exportPageTitle}</h2>
      </header>
      <EmptyState
        title={UI_MESSAGES.exportPageTitle}
        description={UI_MESSAGES.exportPagePlaceholder}
      />
    </section>
  );
}
