import { FileText, X } from 'lucide-react';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { TIMELOG_MESSAGES } from '@/constants/timelog';
import { FILE_STATUS_LABELS, UI_MESSAGES } from '@/constants/ui';
import { cn } from '@/lib/utils';
import type { FileEntry, FileStatus } from '@/models/generated/bindings';

export interface ImportedFileListProps {
  files: FileEntry[];
  onRemove: (file: FileEntry) => void;
  onRequestClearAll: () => void;
  disabled?: boolean;
}

const STATUS_DOT_CLASS: Record<FileStatus, string> = {
  OK: 'bg-success-foreground',
  WITH_WARNINGS: 'bg-warning-foreground',
  FAILED: 'bg-destructive',
};

export function ImportedFileList({
  files,
  onRemove,
  onRequestClearAll,
  disabled = false,
}: ImportedFileListProps) {
  if (files.length === 0) {
    return null;
  }

  return (
    <section
      className="flex min-w-0 flex-col gap-2"
      aria-label={UI_MESSAGES.importedFilesTitle}
    >
      <div className="flex items-center justify-between gap-2">
        <h3 className="flex items-center gap-2 text-sm font-semibold text-foreground">
          <FileText className="size-4 text-muted-foreground" aria-hidden="true" />
          {UI_MESSAGES.importedFilesTitle}
          <Badge variant="secondary">{files.length}</Badge>
        </h3>
        <Button
          variant="ghost"
          size="sm"
          onClick={onRequestClearAll}
          disabled={disabled}
          className="text-muted-foreground hover:bg-destructive/10 hover:text-destructive"
        >
          {UI_MESSAGES.clearFilesAll}
        </Button>
      </div>
      <ul
        className="flex gap-2 overflow-x-auto pb-1 rounded-md focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
        tabIndex={0}
        aria-label={TIMELOG_MESSAGES.fileListScrollLabel}
      >
        {files.map((file) => (
          <li
            key={file.id}
            className="flex shrink-0 items-center gap-2 rounded-full border bg-card py-1 pl-3 pr-1 text-sm shadow-xs"
          >
            <span
              className={cn('size-2 shrink-0 rounded-full', STATUS_DOT_CLASS[file.status])}
              aria-hidden="true"
            />
            <span className="max-w-48 truncate font-medium">{file.fileName}</span>
            <span className="whitespace-nowrap text-xs text-muted-foreground">
              {FILE_STATUS_LABELS[file.status]}
            </span>
            <span className="whitespace-nowrap text-xs tabular-nums text-muted-foreground">
              {TIMELOG_MESSAGES.fileStats(
                file.rowCount,
                file.validRowCount,
                file.warningCount,
              )}
            </span>
            <Button
              variant="ghost"
              size="icon-xs"
              aria-label={TIMELOG_MESSAGES.deleteFileLabel(file.fileName)}
              title={TIMELOG_MESSAGES.deleteFileLabel(file.fileName)}
              onClick={() => onRemove(file)}
              disabled={disabled}
              className="rounded-full text-muted-foreground hover:bg-destructive/10 hover:text-destructive"
            >
              <X aria-hidden="true" />
            </Button>
          </li>
        ))}
      </ul>
    </section>
  );
}
