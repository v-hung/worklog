import { useMemo } from 'react';
import { ClipboardList } from 'lucide-react';
import { DataTable, type DataTableColumn } from '@/components/common/DataTable';
import { Badge } from '@/components/ui/badge';
import { TIMELOG_MESSAGES } from '@/constants/timelog';
import { UI_MESSAGES, SUMMARY_RECORDS_COUNT } from '@/constants/ui';
import type { DailyUserSummary } from '@/models/generated/bindings';
import type { DateRange } from '@/models/ui';
import { CategoryHoursCell } from './CategoryHoursCell';
import { CommentCell } from './CommentCell';

export interface DailySummaryTableProps {
  summaries: DailyUserSummary[];
  selectedUser?: string | null;
  dateRange?: DateRange;
}

const columns: DataTableColumn<DailyUserSummary>[] = [
  {
    key: 'date',
    header: UI_MESSAGES.summaryColumnDate,
    render: (summary) => (
      <span className="font-medium tabular-nums">{summary.date}</span>
    ),
  },
  {
    key: 'mainWork',
    header: UI_MESSAGES.summaryColumnMainWork,
    render: (summary) => <CategoryHoursCell hours={summary.mainWorkHours} />,
    className: 'text-right',
  },
  {
    key: 'support',
    header: UI_MESSAGES.summaryColumnSupport,
    render: (summary) => <CategoryHoursCell hours={summary.supportHours} />,
    className: 'text-right',
  },
  {
    key: 'waiting',
    header: UI_MESSAGES.summaryColumnWaiting,
    render: (summary) => <CategoryHoursCell hours={summary.waitingHours} />,
    className: 'text-right',
  },
  {
    key: 'overtime',
    header: UI_MESSAGES.summaryColumnOvertime,
    render: (summary) => <CategoryHoursCell hours={summary.overtimeHours} />,
    className: 'text-right',
  },
  {
    key: 'total',
    header: UI_MESSAGES.summaryColumnTotal,
    render: (summary) => (
      <CategoryHoursCell hours={summary.totalHours} emphasize />
    ),
    className: 'text-right',
  },
  {
    key: 'comments',
    header: UI_MESSAGES.summaryColumnComments,
    render: (summary) => <CommentCell comments={summary.comments} />,
    className: 'min-w-48 max-w-md',
  },
];

export function DailySummaryTable({
  summaries,
  selectedUser = null,
  dateRange,
}: DailySummaryTableProps) {
  const rows = useMemo(() => {
    if (!selectedUser) {
      return [];
    }
    return summaries
      .filter(
        (summary) =>
          summary.user === selectedUser &&
          (!dateRange ||
            (summary.date >= dateRange.start && summary.date <= dateRange.end)),
      )
      .sort((left, right) => left.date.localeCompare(right.date));
  }, [dateRange, selectedUser, summaries]);

  const emptyMessage = !selectedUser
    ? TIMELOG_MESSAGES.tableEmptyNoPersonnel
    : summaries.some((summary) => summary.user === selectedUser)
      ? TIMELOG_MESSAGES.tableEmptyForRange
      : TIMELOG_MESSAGES.tableEmptyForUser;

  return (
    <section
      id="personnel-summary-panel"
      className="flex min-h-64 flex-1 flex-col gap-2"
      aria-label={UI_MESSAGES.summaryTitle}
    >
      <div className="flex flex-wrap items-center justify-between gap-2">
        <h3 className="section-title flex items-center gap-2">
          <ClipboardList
            className="size-4 text-muted-foreground"
            aria-hidden="true"
          />
          {UI_MESSAGES.summaryTitle}
        </h3>
        <div className="flex flex-wrap items-center gap-2">
          {selectedUser ? (
            <Badge variant="outline" className="max-w-64 truncate">
              {selectedUser}
            </Badge>
          ) : null}
          <Badge variant="secondary">
            {SUMMARY_RECORDS_COUNT(rows.length)}
          </Badge>
        </div>
      </div>
      <DataTable
        columns={columns}
        rows={rows}
        rowKey={(summary) => `${summary.user}-${summary.date}`}
        ariaLabel={UI_MESSAGES.summaryTitle}
        emptyMessage={emptyMessage}
        className="min-h-0 flex-1 overflow-auto"
      />
    </section>
  );
}
