import { useState } from 'react';
import { AlertCircle, Trash2 } from 'lucide-react';
import { ConfirmDialog } from '@/components/common/ConfirmDialog';
import { EmptyState } from '@/components/common/EmptyState';
import { ErrorBanner } from '@/components/common/ErrorBanner';
import { CsvDropzone } from '@/components/files/CsvDropzone';
import { FileWarningList } from '@/components/files/FileWarningList';
import { ImportedFileList } from '@/components/files/ImportedFileList';
import { DailySummaryTable } from '@/components/timelog/DailySummaryTable';
import { Button } from '@/components/ui/button';
import { UI_MESSAGES } from '@/constants/ui';
import { useTimelogSession } from '@/context/TimelogSessionContext';
import type { FileEntry } from '@/models/generated/bindings';

export default function TimelogPage() {
  const {
    files,
    warnings,
    summaries,
    loading,
    error,
    clearError,
    importPaths,
    removeFile,
    clearFiles,
  } = useTimelogSession();

  const [pendingRemoval, setPendingRemoval] = useState<FileEntry | null>(null);
  const [confirmClear, setConfirmClear] = useState(false);

  const handleConfirmRemove = () => {
    const target = pendingRemoval;
    setPendingRemoval(null);
    if (target) {
      void removeFile(target.id);
    }
  };

  const handleConfirmClear = () => {
    setConfirmClear(false);
    void clearFiles();
  };

  return (
    <section className="page-section" aria-labelledby="timelog-page-title">
      <header className="page-header">
        <h2 id="timelog-page-title" className="page-title">
          {UI_MESSAGES.timelogPageTitle}
        </h2>
        <div className="flex flex-wrap items-center gap-2">
          <CsvDropzone onImportPaths={importPaths} disabled={loading} />
          {files.length > 0 ? (
            <Button
              variant="destructive"
              onClick={() => setConfirmClear(true)}
              disabled={loading}
            >
              <Trash2 />
              {UI_MESSAGES.clearFilesAll}
            </Button>
          ) : null}
        </div>
      </header>

      {error ? <ErrorBanner message={error} onDismiss={clearError} /> : null}
      {loading ? (
        <p className="status-row" role="status">
          <AlertCircle className="size-4 animate-pulse" />
          {UI_MESSAGES.loading}
        </p>
      ) : null}

      {files.length === 0 ? (
        <EmptyState
          title={UI_MESSAGES.timelogPageTitle}
          description={UI_MESSAGES.timelogEmptyDescription}
        />
      ) : (
        <>
          <ImportedFileList
            files={files}
            onRemove={setPendingRemoval}
            disabled={loading}
          />
          <FileWarningList warnings={warnings} />
          <DailySummaryTable summaries={summaries} />
        </>
      )}

      <ConfirmDialog
        open={pendingRemoval !== null}
        title={UI_MESSAGES.removeFileTitle}
        message={
          pendingRemoval
            ? `Bạn có chắc chắn muốn xóa tệp ${pendingRemoval.fileName} khỏi phiên làm việc?`
            : ''
        }
        confirmLabel={UI_MESSAGES.removeFileConfirm}
        confirming={loading}
        onConfirm={handleConfirmRemove}
        onCancel={() => setPendingRemoval(null)}
      />

      <ConfirmDialog
        open={confirmClear}
        title={UI_MESSAGES.clearFilesTitle}
        message={UI_MESSAGES.confirmClearFilesMessage}
        confirmLabel={UI_MESSAGES.clearFilesAll}
        confirming={loading}
        onConfirm={handleConfirmClear}
        onCancel={() => setConfirmClear(false)}
      />
    </section>
  );
}
