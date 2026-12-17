import { DataTable, type DataTableColumn } from '@/components/common/DataTable';
import { UI_MESSAGES } from '@/constants/ui';
import type { DailyUserSummary } from '@/models/generated/bindings';
import { CategoryHoursCell } from './CategoryHoursCell';
import { CommentCell } from './CommentCell';

export interface DailySummaryTableProps {
  summaries: DailyUserSummary[];
}

const columns: DataTableColumn<DailyUserSummary>[] = [
  {
    key: 'user',
    header: UI_MESSAGES.summaryColumnUser,
    render: (summary) => summary.user,
  },
  {
    key: 'date',
    header: UI_MESSAGES.summaryColumnDate,
    render: (summary) => summary.date,
  },
  {
    key: 'mainWork',
    header: UI_MESSAGES.summaryColumnMainWork,
    render: (summary) => <CategoryHoursCell hours={summary.mainWorkHours} />,
  },
  {
    key: 'support',
    header: UI_MESSAGES.summaryColumnSupport,
    render: (summary) => <CategoryHoursCell hours={summary.supportHours} />,
  },
  {
    key: 'waiting',
    header: UI_MESSAGES.summaryColumnWaiting,
    render: (summary) => <CategoryHoursCell hours={summary.waitingHours} />,
  },
  {
    key: 'overtime',
    header: UI_MESSAGES.summaryColumnOvertime,
    render: (summary) => <CategoryHoursCell hours={summary.overtimeHours} />,
  },
  {
    key: 'total',
    header: UI_MESSAGES.summaryColumnTotal,
    render: (summary) => <CategoryHoursCell hours={summary.totalHours} />,
  },
  {
    key: 'comments',
    header: UI_MESSAGES.summaryColumnComments,
    render: (summary) => <CommentCell comments={summary.comments} />,
  },
];

export function DailySummaryTable({ summaries }: DailySummaryTableProps) {
  return (
    <section
      className="flex flex-col gap-2"
      aria-label={UI_MESSAGES.summaryTitle}
    >
      <h3 className="section-title">{UI_MESSAGES.summaryTitle}</h3>
      <DataTable
        columns={columns}
        rows={summaries}
        rowKey={(summary) => `${summary.user}-${summary.date}`}
        ariaLabel={UI_MESSAGES.summaryTitle}
        emptyMessage={UI_MESSAGES.empty}
      />
    </section>
  );
}
