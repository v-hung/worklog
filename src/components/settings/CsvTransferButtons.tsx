import { useState } from 'react';
import { open, save } from '@tauri-apps/plugin-dialog';
import { CheckCircle2, Download, Loader2, Upload } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { SETTINGS_MESSAGES } from '@/constants/settings';
import type { CsvExportResult } from '@/models/generated/bindings';

export interface CsvTransferButtonsProps {
  defaultExportFileName: string;
  disabled?: boolean;
  onExport: (path: string) => Promise<CsvExportResult | undefined>;
  onImport: (path: string) => Promise<boolean>;
}

export function CsvTransferButtons({
  defaultExportFileName,
  disabled = false,
  onExport,
  onImport,
}: CsvTransferButtonsProps) {
  const [exporting, setExporting] = useState(false);
  const [importing, setImporting] = useState(false);
  const [lastExport, setLastExport] = useState<CsvExportResult | null>(null);

  const handleExport = async () => {
    const path = await save({
      title: SETTINGS_MESSAGES.exportCsvDialogTitle,
      defaultPath: defaultExportFileName,
      filters: [{ name: 'CSV', extensions: ['csv'] }],
    });
    if (typeof path !== 'string' || !path) {
      return;
    }
    setExporting(true);
    setLastExport(null);
    try {
      const result = await onExport(path);
      if (result) {
        setLastExport(result);
      }
    } catch {
      // Errors are mapped and displayed by the owning hook/panel.
    } finally {
      setExporting(false);
    }
  };

  const handleImport = async () => {
    const selected = await open({
      title: SETTINGS_MESSAGES.importCsvDialogTitle,
      multiple: false,
      filters: [{ name: 'CSV', extensions: ['csv'] }],
    });
    if (typeof selected !== 'string' || !selected) {
      return;
    }
    setImporting(true);
    try {
      await onImport(selected);
    } catch {
      // Errors are mapped and displayed by the owning hook/panel.
    } finally {
      setImporting(false);
    }
  };

  const busy = exporting || importing || disabled;

  return (
    <div className="flex flex-col gap-2">
      <div
        className="flex flex-wrap items-center gap-2"
        role="group"
        aria-label={SETTINGS_MESSAGES.csvTransferLabel}
      >
        <Button
          type="button"
          variant="outline"
          size="sm"
          disabled={busy}
          onClick={() => void handleExport()}
        >
          {exporting ? (
            <Loader2 className="animate-spin" aria-hidden="true" />
          ) : (
            <Download aria-hidden="true" />
          )}
          {exporting ? SETTINGS_MESSAGES.exportingCsv : SETTINGS_MESSAGES.exportCsv}
        </Button>
        <Button
          type="button"
          variant="outline"
          size="sm"
          disabled={busy}
          onClick={() => void handleImport()}
        >
          {importing ? (
            <Loader2 className="animate-spin" aria-hidden="true" />
          ) : (
            <Upload aria-hidden="true" />
          )}
          {importing ? SETTINGS_MESSAGES.importingCsv : SETTINGS_MESSAGES.importCsv}
        </Button>
      </div>
      {lastExport ? (
        <p className="success-pill w-fit" role="status">
          <CheckCircle2 aria-hidden="true" />
          {SETTINGS_MESSAGES.exportSuccess}:{' '}
          <span className="font-medium">{lastExport.fileName}</span>
        </p>
      ) : null}
    </div>
  );
}
