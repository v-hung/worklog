import { useEffect, useState } from 'react';
import { open } from '@tauri-apps/plugin-dialog';
import { Loader2 } from 'lucide-react';
import { ConfirmDialog } from '@/components/common/ConfirmDialog';
import { EmptyState } from '@/components/common/EmptyState';
import { ErrorBanner } from '@/components/common/ErrorBanner';
import { FileWarningList } from '@/components/files/FileWarningList';
import { ImportedFileList } from '@/components/files/ImportedFileList';
import { ExportSuccessBanner } from '@/components/report/ExportSuccessBanner';
import { DailySummaryTable } from '@/components/timelog/DailySummaryTable';
import { PersonnelCarousel } from '@/components/timelog/PersonnelCarousel';
import { TimelogToolbar } from '@/components/timelog/TimelogToolbar';
import { TIMELOG_MESSAGES } from '@/constants/timelog';
import { UI_MESSAGES } from '@/constants/ui';
import { useTimelogSession } from '@/context/TimelogSessionContext';
import { useReportConfig } from '@/hooks/useReportConfig';
import type { ExportResult, FileEntry } from '@/models/generated/bindings';
import { openExportedFile } from '@/services/ipc';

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
    removeUser,
    clearFiles,
    dateRange,
    selectedUser,
    setDateRange,
    setSelectedUser,
  } = useTimelogSession();

  const {
    defaults,
    exporting,
    error: reportError,
    clearError: clearReportError,
    loadDefaults,
    exportReport,
  } = useReportConfig();

  useEffect(() => {
    void loadDefaults();
  }, [loadDefaults]);

  const [pendingRemoval, setPendingRemoval] = useState<FileEntry | null>(null);
  const [confirmClear, setConfirmClear] = useState(false);
  const [exportNotice, setExportNotice] = useState<ExportResult | null>(null);
  const [openError, setOpenError] = useState<string | null>(null);

  const handleExport = async () => {
    let selected: string | string[] | null;
    try {
      selected = await open({
        title: UI_MESSAGES.exportFolderDialogTitle,
        directory: true,
        multiple: false,
        defaultPath: defaults?.defaultOutputDir || undefined,
      });
    } catch {
      return;
    }
    if (typeof selected !== 'string' || !selected) {
      return;
    }
    const exported = await exportReport(selected);
    if (exported) {
      setOpenError(null);
      setExportNotice(exported);
    }
  };

  const handleOpenExport = async () => {
    if (!exportNotice) {
      return;
    }
    setOpenError(null);
    try {
      await openExportedFile(exportNotice.outputPath);
    } catch {
      setOpenError(UI_MESSAGES.openExportFailed);
    }
  };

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

  const hasPersonnel = summaries.length > 0;

  return (
    <section className="page-section" aria-labelledby="timelog-page-title">
      <header className="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1">
        <h2 id="timelog-page-title" className="page-title">
          {UI_MESSAGES.timelogPageTitle}
        </h2>
        <p className="text-sm text-muted-foreground">
          {TIMELOG_MESSAGES.pageDescription}
        </p>
      </header>

      {exportNotice ? (
        <ExportSuccessBanner
          outputPath={exportNotice.outputPath}
          onOpen={() => void handleOpenExport()}
          onDismiss={() => setExportNotice(null)}
        />
      ) : null}

      <TimelogToolbar
        files={files}
        hasPersonnel={hasPersonnel}
        dateRange={dateRange}
        loading={loading}
        exporting={exporting}
        onImportPaths={importPaths}
        onDateRangeChange={setDateRange}
        onExport={handleExport}
      />

      {error ? <ErrorBanner message={error} onDismiss={clearError} /> : null}
      {reportError ? (
        <ErrorBanner message={reportError} onDismiss={clearReportError} />
      ) : null}
      {openError ? (
        <ErrorBanner message={openError} onDismiss={() => setOpenError(null)} />
      ) : null}

      {loading ? (
        <div
          className="flex items-center gap-2 rounded-lg border bg-card px-3 py-2 text-sm text-muted-foreground"
          role="status"
        >
          <Loader2 className="size-4 animate-spin" aria-hidden="true" />
          {UI_MESSAGES.loading}
        </div>
      ) : null}

      {files.length === 0 ? (
        <EmptyState
          title={UI_MESSAGES.timelogPageTitle}
          description={UI_MESSAGES.timelogEmptyDescription}
          className="bg-card"
        />
      ) : (
        <>
          <ImportedFileList
            files={files}
            onRemove={setPendingRemoval}
            onRequestClearAll={() => setConfirmClear(true)}
            disabled={loading}
          />
          <FileWarningList warnings={warnings} />
          <PersonnelCarousel
            summaries={summaries}
            selectedUser={selectedUser}
            onSelectUser={setSelectedUser}
            onRemoveUser={removeUser}
            disabled={loading}
          />
          <DailySummaryTable
            summaries={summaries}
            selectedUser={selectedUser}
            dateRange={dateRange}
          />
        </>
      )}

      <ConfirmDialog
        open={pendingRemoval !== null}
        title={UI_MESSAGES.removeFileTitle}
        message={
          pendingRemoval
            ? TIMELOG_MESSAGES.removeFileMessage(pendingRemoval.fileName)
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
