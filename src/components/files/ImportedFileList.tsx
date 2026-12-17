import { Trash2 } from 'lucide-react';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { FILE_STATUS_LABELS, UI_MESSAGES } from '@/constants/ui';
import type { FileEntry, FileStatus } from '@/models/generated/bindings';

export interface ImportedFileListProps {
  files: FileEntry[];
  onRemove: (file: FileEntry) => void;
  disabled?: boolean;
}

const STATUS_BADGE_VARIANT: Record<
  FileStatus,
  'default' | 'secondary' | 'destructive'
> = {
  OK: 'default',
  WITH_WARNINGS: 'secondary',
  FAILED: 'destructive',
};

export function ImportedFileList({
  files,
  onRemove,
  disabled = false,
}: ImportedFileListProps) {
  if (files.length === 0) {
    return null;
  }

  return (
    <section
      className="flex flex-col gap-2"
      aria-label={UI_MESSAGES.importedFilesTitle}
    >
      <h3 className="section-title">
        {UI_MESSAGES.importedFilesTitle}
      </h3>
      <ul className="flex flex-col gap-2">
        {files.map((file) => (
          <li
            key={file.id}
            className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2 rounded-lg border bg-card px-3 py-2.5"
          >
            <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
              <span className="font-medium">{file.fileName}</span>
              <span className="text-xs text-muted-foreground">
                {file.rowCount} dòng • {file.validRowCount} hợp lệ •{' '}
                {file.warningCount} cảnh báo
              </span>
              <Badge variant={STATUS_BADGE_VARIANT[file.status]}>
                {FILE_STATUS_LABELS[file.status]}
              </Badge>
            </div>
            <Button
              variant="destructive"
              size="sm"
              aria-label={`Xóa ${file.fileName}`}
              onClick={() => onRemove(file)}
              disabled={disabled}
            >
              <Trash2 />
              Xóa
            </Button>
          </li>
        ))}
      </ul>
    </section>
  );
}
