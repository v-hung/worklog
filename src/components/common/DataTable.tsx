import type { ReactNode } from 'react';
import { Inbox } from 'lucide-react';
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@/components/ui/table';
import { UI_MESSAGES } from '@/constants/ui';
import { cn } from '@/lib/utils';

export interface DataTableColumn<T> {
  key: string;
  header: ReactNode;
  render: (row: T, rowIndex: number) => ReactNode;
  className?: string;
}

export interface DataTableProps<T> {
  columns: DataTableColumn<T>[];
  rows: T[];
  rowKey: (row: T, rowIndex: number) => string;
  ariaLabel?: string;
  emptyMessage?: string;
  className?: string;
}

export function DataTable<T>({
  columns,
  rows,
  rowKey,
  ariaLabel,
  emptyMessage = UI_MESSAGES.empty,
  className,
}: DataTableProps<T>) {
  return (
    <div className={cn('rounded-xl border bg-card shadow-xs', className)}>
      <Table aria-label={ariaLabel}>
        <TableHeader className="sticky top-0 z-10 bg-muted">
          <TableRow>
            {columns.map((column) => (
              <TableHead key={column.key} scope="col" className={column.className}>
                {column.header}
              </TableHead>
            ))}
          </TableRow>
        </TableHeader>
        <TableBody>
          {rows.length === 0 ? (
            <TableRow>
              <TableCell
                colSpan={Math.max(columns.length, 1)}
                className="h-28 text-center text-muted-foreground"
              >
                <span
                  className="inline-flex flex-col items-center gap-1.5"
                  role="status"
                >
                  <Inbox className="size-5" aria-hidden="true" />
                  <span>{emptyMessage}</span>
                </span>
              </TableCell>
            </TableRow>
          ) : (
            rows.map((row, rowIndex) => (
              <TableRow key={rowKey(row, rowIndex)}>
                {columns.map((column) => (
                  <TableCell
                    key={column.key}
                    className={cn('align-top', column.className)}
                  >
                    {column.render(row, rowIndex)}
                  </TableCell>
                ))}
              </TableRow>
            ))
          )}
        </TableBody>
      </Table>
    </div>
  );
}
