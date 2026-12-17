import { Download, Loader2 } from 'lucide-react';
import { CsvDropzone } from '@/components/files/CsvDropzone';
import { Button } from '@/components/ui/button';
import { TIMELOG_MESSAGES } from '@/constants/timelog';
import { UI_MESSAGES } from '@/constants/ui';
import type { FileEntry } from '@/models/generated/bindings';
import type { DateRange } from '@/models/ui';
import {
  DateRangeFields,
  hasDateRangeErrors,
} from './DateRangeFields';

export interface TimelogToolbarProps {
  files: FileEntry[];
  hasPersonnel: boolean;
  dateRange: DateRange;
  loading: boolean;
  exporting: boolean;
  onImportPaths: (paths: string[]) => void | Promise<void>;
  onDateRangeChange: (range: DateRange) => void;
  onExport: () => unknown;
}

const EXPORT_HINT_ID = 'timelog-export-hint';

function exportHintText(
  files: FileEntry[],
  hasPersonnel: boolean,
  dateRange: DateRange,
  loading: boolean,
  exporting: boolean,
): string {
  if (loading || exporting) {
    return TIMELOG_MESSAGES.exportDisabledBusy;
  }
  if (files.length === 0) {
    return TIMELOG_MESSAGES.exportDisabledNoFiles;
  }
  if (!hasPersonnel) {
    return TIMELOG_MESSAGES.exportDisabledNoPersonnel;
  }
  if (hasDateRangeErrors(dateRange)) {
    return TIMELOG_MESSAGES.exportDisabledInvalidDateRange;
  }
  return TIMELOG_MESSAGES.exportReadyHint;
}

export function TimelogToolbar({
  files,
  hasPersonnel,
  dateRange,
  loading,
  exporting,
  onImportPaths,
  onDateRangeChange,
  onExport,
}: TimelogToolbarProps) {
  const busy = loading || exporting;
  const exportDisabled =
    busy ||
    files.length === 0 ||
    !hasPersonnel ||
    hasDateRangeErrors(dateRange);
  const hint = exportHintText(
    files,
    hasPersonnel,
    dateRange,
    loading,
    exporting,
  );

  return (
    <section
      className="surface-card flex flex-col gap-4 p-3 md:flex-row md:items-end md:justify-between md:px-4"
      role="region"
      aria-label={TIMELOG_MESSAGES.toolbarLabel}
      aria-busy={busy || undefined}
    >
      <div className="flex flex-col gap-3 md:flex-row md:items-end md:gap-5">
        <CsvDropzone onImportPaths={onImportPaths} disabled={busy} />
        <DateRangeFields
          dateRange={dateRange}
          onChange={onDateRangeChange}
          disabled={busy}
        />
      </div>

      <div className="flex flex-col items-stretch gap-1.5 md:items-end">
        <Button
          type="button"
          size="default"
          onClick={() => void onExport()}
          disabled={exportDisabled}
          aria-label={UI_MESSAGES.exportReport}
          aria-describedby={EXPORT_HINT_ID}
          className="h-9 px-4"
        >
          {exporting ? (
            <Loader2 className="animate-spin" aria-hidden="true" />
          ) : (
            <Download aria-hidden="true" />
          )}
          {exporting ? UI_MESSAGES.exporting : UI_MESSAGES.exportReport}
        </Button>
        <p id={EXPORT_HINT_ID} className="text-xs text-muted-foreground">
          {hint}
        </p>
      </div>
    </section>
  );
}
