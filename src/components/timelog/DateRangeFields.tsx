import { useId, useState } from 'react';
import { AlertCircle, CalendarDays } from 'lucide-react';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { TIMELOG_MESSAGES } from '@/constants/timelog';
import { cn } from '@/lib/utils';
import type { DateRange } from '@/models/ui';

const ISO_DATE_PATTERN = /^(\d{4})-(\d{2})-(\d{2})$/;

export function isValidDateRangeIsoDate(value: string): boolean {
  const match = ISO_DATE_PATTERN.exec(value);
  if (!match) {
    return false;
  }
  const year = Number(match[1]);
  const month = Number(match[2]);
  const day = Number(match[3]);
  if (year < 1 || month < 1 || month > 12 || day < 1) {
    return false;
  }
  const days = new Date(Date.UTC(year, month, 0)).getUTCDate();
  return day <= days;
}

export interface DateRangeFieldErrors {
  start?: string;
  end?: string;
  range?: string;
}

export function validateDateRange(dateRange: DateRange): DateRangeFieldErrors {
  const errors: DateRangeFieldErrors = {};
  const start = dateRange.start.trim();
  const end = dateRange.end.trim();

  if (!start) {
    errors.start = TIMELOG_MESSAGES.dateStartRequired;
  } else if (!isValidDateRangeIsoDate(start)) {
    errors.start = TIMELOG_MESSAGES.dateStartInvalid;
  }

  if (!end) {
    errors.end = TIMELOG_MESSAGES.dateEndRequired;
  } else if (!isValidDateRangeIsoDate(end)) {
    errors.end = TIMELOG_MESSAGES.dateEndInvalid;
  }

  if (!errors.start && !errors.end && start > end) {
    errors.range = TIMELOG_MESSAGES.dateRangeReversed;
  }

  return errors;
}

export function hasDateRangeErrors(dateRange: DateRange): boolean {
  const errors = validateDateRange(dateRange);
  return Boolean(errors.start || errors.end || errors.range);
}

export interface DateRangeFieldsProps {
  dateRange: DateRange;
  onChange: (range: DateRange) => void;
  disabled?: boolean;
}

export function DateRangeFields({
  dateRange,
  onChange,
  disabled = false,
}: DateRangeFieldsProps) {
  const baseId = useId();
  const startId = `${baseId}-start`;
  const endId = `${baseId}-end`;
  const startErrorId = `${baseId}-start-error`;
  const endErrorId = `${baseId}-end-error`;
  const rangeErrorId = `${baseId}-range-error`;
  const [touched, setTouched] = useState({ start: false, end: false });

  const errors = validateDateRange(dateRange);
  const showStartError = touched.start && Boolean(errors.start);
  const showEndError = touched.end && Boolean(errors.end);
  const showRangeError =
    (touched.start || touched.end) && Boolean(errors.range);

  const startInvalid =
    (touched.start && Boolean(errors.start)) ||
    (showRangeError && Boolean(errors.range));
  const endInvalid =
    (touched.end && Boolean(errors.end)) ||
    (showRangeError && Boolean(errors.range));

  const startDescribedBy = [
    showStartError ? startErrorId : null,
    showRangeError ? rangeErrorId : null,
  ]
    .filter(Boolean)
    .join(' ');
  const endDescribedBy = [
    showEndError ? endErrorId : null,
    showRangeError ? rangeErrorId : null,
  ]
    .filter(Boolean)
    .join(' ');

  return (
    <div
      className="flex flex-wrap items-end gap-3"
      role="group"
      aria-label={TIMELOG_MESSAGES.dateRangeLabel}
    >
      <div className="field-stack">
        <Label htmlFor={startId} className="inline-flex items-center gap-1.5">
          <CalendarDays className="size-3.5" aria-hidden="true" />
          {TIMELOG_MESSAGES.dateStartLabel}
        </Label>
        <Input
          id={startId}
          type="date"
          value={dateRange.start}
          disabled={disabled}
          aria-invalid={startInvalid ? 'true' : undefined}
          aria-describedby={startDescribedBy || undefined}
          onChange={(event) => {
            setTouched((current) => ({ ...current, start: true }));
            onChange({ ...dateRange, start: event.target.value });
          }}
        />
        {showStartError ? (
          <p
            id={startErrorId}
            role="alert"
            className={cn('field-error')}
          >
            <AlertCircle className="mt-0.5 size-3 shrink-0" aria-hidden="true" />
            {errors.start}
          </p>
        ) : null}
      </div>

      <div className="field-stack">
        <Label htmlFor={endId} className="inline-flex items-center gap-1.5">
          <CalendarDays className="size-3.5" aria-hidden="true" />
          {TIMELOG_MESSAGES.dateEndLabel}
        </Label>
        <Input
          id={endId}
          type="date"
          value={dateRange.end}
          disabled={disabled}
          aria-invalid={endInvalid ? 'true' : undefined}
          aria-describedby={endDescribedBy || undefined}
          onChange={(event) => {
            setTouched((current) => ({ ...current, end: true }));
            onChange({ ...dateRange, end: event.target.value });
          }}
        />
        {showEndError ? (
          <p id={endErrorId} role="alert" className="field-error">
            <AlertCircle className="mt-0.5 size-3 shrink-0" aria-hidden="true" />
            {errors.end}
          </p>
        ) : null}
      </div>

      {showRangeError ? (
        <p id={rangeErrorId} role="alert" className="field-error pb-2">
          <AlertCircle className="mt-0.5 size-3 shrink-0" aria-hidden="true" />
          {errors.range}
        </p>
      ) : null}
    </div>
  );
}
