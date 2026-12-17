import { render, screen, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import { DailySummaryTable } from '@/components/timelog/DailySummaryTable';
import { TIMELOG_MESSAGES } from '@/constants/timelog';
import type { DailyUserSummary } from '@/models/generated/bindings';

const summaries: DailyUserSummary[] = [
  {
    user: 'Trần Văn A',
    date: '2026-12-01',
    mainWorkHours: 8,
    supportHours: 0,
    waitingHours: 0,
    overtimeHours: 0,
    totalHours: 8,
    comments: ['Dòng đầu'],
  },
  {
    user: 'Trần Văn A',
    date: '2026-12-17',
    mainWorkHours: 4,
    supportHours: 0,
    waitingHours: 0,
    overtimeHours: 0,
    totalHours: 4,
    comments: ['Dòng cuối'],
  },
];

describe('DailySummaryTable date range', () => {
  it('shows only rows inside the selected range and updates when it changes', () => {
    const { rerender } = render(
      <DailySummaryTable
        summaries={summaries}
        selectedUser="Trần Văn A"
        dateRange={{ start: '2026-12-01', end: '2026-12-10' }}
      />,
    );
    const table = screen.getByRole('table');
    expect(within(table).getByText('2026-12-01')).toBeInTheDocument();
    expect(within(table).queryByText('2026-12-17')).not.toBeInTheDocument();

    rerender(
      <DailySummaryTable
        summaries={summaries}
        selectedUser="Trần Văn A"
        dateRange={{ start: '2026-12-15', end: '2026-12-31' }}
      />,
    );
    expect(within(table).getByText('2026-12-17')).toBeInTheDocument();
    expect(within(table).queryByText('2026-12-01')).not.toBeInTheDocument();
  });

  it('explains that the personnel has no hours in the selected range', () => {
    render(
      <DailySummaryTable
        summaries={summaries}
        selectedUser="Trần Văn A"
        dateRange={{ start: '2027-01-01', end: '2027-01-31' }}
      />,
    );
    expect(
      screen.getByText(TIMELOG_MESSAGES.tableEmptyForRange),
    ).toBeInTheDocument();
  });
});
