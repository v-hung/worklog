import { useOutletContext } from 'react-router-dom';
import { AlertCircle, AlertTriangle, Loader2, Save } from 'lucide-react';
import { toast } from 'sonner';
import { ErrorBanner } from '@/components/common/ErrorBanner';
import type { SettingsOutletContext } from '@/components/settings/settings-context';
import { CsvTransferButtons } from '@/components/settings/CsvTransferButtons';
import { InlineHolidayTable } from '@/components/settings/InlineHolidayTable';
import { Button } from '@/components/ui/button';
import { Skeleton } from '@/components/ui/skeleton';
import { SETTINGS_MESSAGES } from '@/constants/settings';
import { UI_MESSAGES } from '@/constants/ui';

export function HolidaySettingsPanel() {
  const { holidays: holidayState } = useOutletContext<SettingsOutletContext>();
  const {
    holidays,
    loading,
    saving,
    dirty,
    error,
    fieldErrors,
    csvErrors,
    clearError,
    addHoliday,
    updateHoliday,
    removeHoliday,
    saveHolidays,
    importHolidaysCsv,
    exportHolidaysCsv,
  } = holidayState;

  const handleSave = async () => {
    const success = await saveHolidays();
    if (success) {
      toast.success(SETTINGS_MESSAGES.holidaysSaved);
    }
  };

  const handleImport = async (path: string): Promise<boolean> => {
    const success = await importHolidaysCsv(path);
    if (success) {
      toast.success(SETTINGS_MESSAGES.importSuccess);
    }
    return success;
  };

  const busy = loading || saving;

  return (
    <section
      className="surface-card flex flex-col gap-4"
      aria-labelledby="holiday-settings-title"
      aria-busy={busy || undefined}
    >
      <header className="flex flex-col gap-1">
        <h3 id="holiday-settings-title" className="text-lg font-semibold">
          {SETTINGS_MESSAGES.holidaysPanelTitle}
        </h3>
        <p className="text-sm text-muted-foreground">
          {SETTINGS_MESSAGES.holidaysPanelDescription}
        </p>
      </header>

      <div className="panel-toolbar">
        <CsvTransferButtons
          defaultExportFileName={SETTINGS_MESSAGES.holidaysCsvFileName}
          disabled={busy}
          onExport={exportHolidaysCsv}
          onImport={handleImport}
        />
        <Button
          type="button"
          onClick={() => void handleSave()}
          disabled={busy}
        >
          {saving ? (
            <Loader2 className="animate-spin" aria-hidden="true" />
          ) : (
            <Save aria-hidden="true" />
          )}
          {saving ? UI_MESSAGES.saving : UI_MESSAGES.saveHolidays}
        </Button>
      </div>

      {dirty ? (
        <p className="warning-pill w-fit" role="status">
          <AlertTriangle aria-hidden="true" />
          {SETTINGS_MESSAGES.unsavedChanges}
        </p>
      ) : null}

      {error ? (
        <ErrorBanner
          message={error}
          title={UI_MESSAGES.errorTitle}
          onDismiss={clearError}
        />
      ) : null}

      {csvErrors.length > 0 ? (
        <div
          role="alert"
          className="flex flex-col gap-1.5 rounded-lg border border-destructive/40 bg-destructive/5 p-3 text-sm text-destructive"
        >
          <p className="flex items-center gap-1.5 font-medium">
            <AlertCircle className="size-4" aria-hidden="true" />
            {UI_MESSAGES.csvErrorsTitle}
          </p>
          {csvErrors.map((csvError, index) => (
            <p key={`${index}-${csvError}`}>{csvError}</p>
          ))}
        </div>
      ) : null}

      {loading ? (
        <div
          className="flex flex-col gap-2"
          role="status"
          aria-label={UI_MESSAGES.loading}
        >
          <p className="status-row">
            <Loader2 className="size-4 animate-spin" aria-hidden="true" />
            {UI_MESSAGES.loading}
          </p>
          <Skeleton className="h-9 w-full" />
          <Skeleton className="h-9 w-full" />
          <Skeleton className="h-9 w-full" />
        </div>
      ) : (
        <InlineHolidayTable
          holidays={holidays}
          fieldErrors={fieldErrors}
          disabled={saving}
          onAdd={() => addHoliday({ date: '', name: '' })}
          onUpdate={updateHoliday}
          onRemove={removeHoliday}
        />
      )}
    </section>
  );
}
