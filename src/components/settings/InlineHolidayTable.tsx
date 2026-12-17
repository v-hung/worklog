import { useEffect, useState } from 'react';
import { AlertCircle, CalendarDays, Plus, Trash2 } from 'lucide-react';
import { ConfirmDialog } from '@/components/common/ConfirmDialog';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@/components/ui/table';
import { SETTINGS_MESSAGES } from '@/constants/settings';
import { UI_MESSAGES } from '@/constants/ui';
import type { HolidayFieldError } from '@/hooks/useHolidays';
import type { Holiday } from '@/models/generated/bindings';

export interface InlineHolidayTableProps {
  holidays: Holiday[];
  fieldErrors?: HolidayFieldError[];
  disabled?: boolean;
  onAdd: () => void;
  onUpdate: (index: number, holiday: Holiday) => void;
  onRemove: (index: number) => void;
}

interface CellErrorsProps {
  errors: HolidayFieldError[];
  idPrefix: string;
}

function CellErrors({ errors, idPrefix }: CellErrorsProps) {
  if (errors.length === 0) {
    return null;
  }
  return (
    <div className="mt-1 flex flex-col gap-0.5">
      {errors.map((error, position) => (
        <p
          key={`${idPrefix}-${position}`}
          id={`${idPrefix}-${position}`}
          role="alert"
          className="mt-1 flex items-start gap-1 text-xs text-destructive"
        >
          <AlertCircle className="mt-0.5 size-3 shrink-0" aria-hidden="true" />
          <span>{error.reason}</span>
        </p>
      ))}
    </div>
  );
}

function errorIds(errors: HolidayFieldError[], idPrefix: string): string | undefined {
  if (errors.length === 0) {
    return undefined;
  }
  return errors.map((_, position) => `${idPrefix}-${position}`).join(' ');
}

export function InlineHolidayTable({
  holidays,
  fieldErrors = [],
  disabled = false,
  onAdd,
  onUpdate,
  onRemove,
}: InlineHolidayTableProps) {
  const [drafts, setDrafts] = useState<Holiday[]>(holidays);
  const [pendingRemoveIndex, setPendingRemoveIndex] = useState<number | null>(
    null,
  );

  useEffect(() => {
    setDrafts(holidays);
  }, [holidays]);

  const updateField = (index: number, patch: Partial<Holiday>) => {
    const current = drafts[index];
    if (!current) {
      return;
    }
    const next = { ...current, ...patch };
    setDrafts((previous) =>
      previous.map((item, itemIndex) => (itemIndex === index ? next : item)),
    );
    onUpdate(index, next);
  };

  const pendingHoliday =
    pendingRemoveIndex !== null ? holidays[pendingRemoveIndex] : undefined;
  const pendingLabel = pendingHoliday
    ? pendingHoliday.date.trim() ||
      SETTINGS_MESSAGES.rowNumber(pendingRemoveIndex ?? 0)
    : '';

  const handleConfirmRemove = () => {
    if (pendingRemoveIndex !== null) {
      onRemove(pendingRemoveIndex);
    }
    setPendingRemoveIndex(null);
  };

  return (
    <div className="flex flex-col gap-3">
      <div>
        <Button type="button" variant="outline" onClick={onAdd} disabled={disabled}>
          <Plus aria-hidden="true" />
          {SETTINGS_MESSAGES.addHolidayRow}
        </Button>
      </div>

      {drafts.length === 0 ? (
        <div
          className="flex flex-col items-center gap-1.5 rounded-lg border border-dashed bg-muted/30 p-6 text-center"
          role="status"
        >
          <CalendarDays className="size-5 text-muted-foreground" aria-hidden="true" />
          <p className="font-medium">{SETTINGS_MESSAGES.holidaysEmptyTitle}</p>
          <p className="text-sm text-muted-foreground">
            {SETTINGS_MESSAGES.holidaysEmptyDescription}
          </p>
        </div>
      ) : (
        <div className="overflow-x-auto rounded-lg border bg-card shadow-xs">
          <Table aria-label={SETTINGS_MESSAGES.holidaysTableLabel}>
            <TableHeader>
              <TableRow>
                <TableHead scope="col">{UI_MESSAGES.employeeTableIndex}</TableHead>
                <TableHead scope="col">
                  {SETTINGS_MESSAGES.holidayDateLabel}
                </TableHead>
                <TableHead scope="col">
                  {SETTINGS_MESSAGES.holidayNameLabel}
                </TableHead>
                <TableHead scope="col">{UI_MESSAGES.employeeTableActions}</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {drafts.map((holiday, index) => {
                const sourceHoliday = holidays[index] ?? holiday;
                const dateErrors = fieldErrors.filter(
                  (error) => error.index === index && error.field === 'date',
                );
                const nameErrors = fieldErrors.filter(
                  (error) => error.index === index && error.field === 'name',
                );
                const dateId = `holiday-date-${index}`;
                const nameId = `holiday-name-${index}`;
                return (
                  <TableRow key={index}>
                    <TableCell>{index + 1}</TableCell>
                    <TableCell className="min-w-40">
                      <Label htmlFor={dateId} className="sr-only">
                        {`${SETTINGS_MESSAGES.holidayDateLabel} ${SETTINGS_MESSAGES.rowNumber(index)}`}
                      </Label>
                      <Input
                        id={dateId}
                        type="date"
                        value={holiday.date}
                        placeholder={SETTINGS_MESSAGES.holidayDatePlaceholder}
                        disabled={disabled}
                        aria-invalid={dateErrors.length > 0 ? 'true' : undefined}
                        aria-describedby={errorIds(dateErrors, `${dateId}-error`)}
                        onChange={(event) =>
                          updateField(index, { date: event.target.value })
                        }
                      />
                      <CellErrors errors={dateErrors} idPrefix={`${dateId}-error`} />
                    </TableCell>
                    <TableCell className="min-w-56">
                      <Label htmlFor={nameId} className="sr-only">
                        {`${SETTINGS_MESSAGES.holidayNameLabel} ${SETTINGS_MESSAGES.rowNumber(index)}`}
                      </Label>
                      <Input
                        id={nameId}
                        value={holiday.name}
                        placeholder={SETTINGS_MESSAGES.holidayNamePlaceholder}
                        disabled={disabled}
                        aria-invalid={nameErrors.length > 0 ? 'true' : undefined}
                        aria-describedby={errorIds(nameErrors, `${nameId}-error`)}
                        onChange={(event) =>
                          updateField(index, { name: event.target.value })
                        }
                      />
                      <CellErrors errors={nameErrors} idPrefix={`${nameId}-error`} />
                    </TableCell>
                    <TableCell>
                      <Button
                        type="button"
                        variant="ghost"
                        size="sm"
                        disabled={disabled}
                        aria-label={`${SETTINGS_MESSAGES.removeHolidayRow} ${
                          sourceHoliday.date.trim() ||
                          SETTINGS_MESSAGES.rowNumber(index)
                        }`}
                        onClick={() => setPendingRemoveIndex(index)}
                      >
                        <Trash2 aria-hidden="true" />
                        {SETTINGS_MESSAGES.removeHolidayRow}
                      </Button>
                    </TableCell>
                  </TableRow>
                );
              })}
            </TableBody>
          </Table>
        </div>
      )}

      <ConfirmDialog
        open={pendingRemoveIndex !== null}
        title={SETTINGS_MESSAGES.deleteHolidayTitle}
        message={SETTINGS_MESSAGES.deleteHolidayMessage(pendingLabel)}
        confirmLabel={SETTINGS_MESSAGES.deleteConfirm}
        onConfirm={handleConfirmRemove}
        onCancel={() => setPendingRemoveIndex(null)}
      />
    </div>
  );
}
