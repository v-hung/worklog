import { useEffect } from 'react';
import { open } from '@tauri-apps/plugin-dialog';
import { CalendarDays, Download, RefreshCw } from 'lucide-react';
import { toast } from 'sonner';
import { EmptyState } from '@/components/common/EmptyState';
import { ErrorBanner } from '@/components/common/ErrorBanner';
import { ExportResultPanel } from '@/components/report/ExportResultPanel';
import { HolidayEditor } from '@/components/report/HolidayEditor';
import { MonthPeriodPicker } from '@/components/report/MonthPeriodPicker';
import { ReportOverrideForm } from '@/components/report/ReportOverrideForm';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Skeleton } from '@/components/ui/skeleton';
import { UI_MESSAGES } from '@/constants/ui';
import { useTimelogSession } from '@/context/TimelogSessionContext';
import { useReportConfig } from '@/hooks/useReportConfig';

export default function ExportPage() {
  const { files, summaries } = useTimelogSession();
  const {
    config,
    calendar,
    result,
    loading,
    previewing,
    exporting,
    savingHolidays,
    error,
    clearError,
    loadDefaults,
    changeMonth,
    updateConfig,
    setHolidays,
    previewCalendar,
    exportReport,
    saveHolidays,
  } = useReportConfig();

  useEffect(() => {
    void loadDefaults();
  }, [loadDefaults]);

  const handleChooseOutputDir = async () => {
    const selected = await open({
      directory: true,
      multiple: false,
      title: UI_MESSAGES.chooseOutputDir,
    });
    if (typeof selected === 'string') {
      updateConfig({ outputDir: selected });
    }
  };

  const handleChooseTemplate = async () => {
    const selected = await open({
      multiple: false,
      title: UI_MESSAGES.chooseTemplate,
      filters: [{ name: 'Excel', extensions: ['xlsx'] }],
    });
    if (typeof selected === 'string') {
      updateConfig({ templatePath: selected });
    }
  };

  const handleSaveHolidays = async () => {
    const saved = await saveHolidays();
    if (saved) {
      toast.success(UI_MESSAGES.holidaysSaved);
    }
  };

  const busy = loading || previewing || exporting;

  return (
    <section className="page-section" aria-labelledby="export-page-title">
      <header className="page-header">
        <h2 id="export-page-title" className="page-title">
          {UI_MESSAGES.exportPageTitle}
        </h2>
        {config ? (
          <div className="flex flex-wrap items-center gap-2">
            <Button
              variant="outline"
              onClick={() => void previewCalendar()}
              disabled={busy}
            >
              <RefreshCw />
              {previewing ? UI_MESSAGES.previewing : UI_MESSAGES.previewCalendar}
            </Button>
            <Button
              onClick={() => void exportReport()}
              disabled={busy}
            >
              <Download />
              {exporting ? UI_MESSAGES.exporting : UI_MESSAGES.exportReport}
            </Button>
          </div>
        ) : null}
      </header>

      <p className="text-sm text-muted-foreground">
        {UI_MESSAGES.sessionFilesLabel}: {files.length} ·{' '}
        {UI_MESSAGES.sessionSummariesLabel}: {summaries.length}
      </p>

      {error ? <ErrorBanner message={error} onDismiss={clearError} /> : null}

      {loading && !config ? (
        <div className="loading-panel" role="status" aria-label={UI_MESSAGES.loading}>
          <Skeleton className="h-24 w-full" />
          <Skeleton className="h-48 w-full" />
        </div>
      ) : null}

      {!loading && !config ? (
        <EmptyState
          title={UI_MESSAGES.exportPageTitle}
          description={UI_MESSAGES.reportNoConfig}
          action={
            <Button onClick={() => void loadDefaults()}>
              {UI_MESSAGES.retry}
            </Button>
          }
        />
      ) : null}

      {config ? (
        <>
          <MonthPeriodPicker
            year={config.year}
            month={config.month}
            disabled={busy}
            onChange={changeMonth}
          />
          <ReportOverrideForm
            config={config}
            disabled={busy}
            onChooseOutputDir={() => void handleChooseOutputDir()}
            onChooseTemplate={() => void handleChooseTemplate()}
            onChange={updateConfig}
          />
          <HolidayEditor
            holidays={config.holidays}
            disabled={busy}
            onChange={setHolidays}
          />
          <div>
            <Button
              variant="outline"
              size="sm"
              onClick={() => void handleSaveHolidays()}
              disabled={busy || savingHolidays}
            >
              {savingHolidays ? UI_MESSAGES.saving : UI_MESSAGES.saveHolidays}
            </Button>
          </div>

          <Card aria-label={UI_MESSAGES.calendarPreviewTitle}>
            <CardHeader>
              <CardTitle>{UI_MESSAGES.calendarPreviewTitle}</CardTitle>
            </CardHeader>
            <CardContent className="flex flex-col gap-3">
              {calendar ? (
                <>
                  <div className="flex flex-wrap items-center gap-3 text-sm">
                    <Badge variant="secondary">
                      {UI_MESSAGES.calendarWorkingDaysLabel}:{' '}
                      {calendar.workingDays}
                    </Badge>
                    <Badge variant="outline">
                      {UI_MESSAGES.calendarHolidayDaysLabel}:{' '}
                      {calendar.holidayDays}
                    </Badge>
                  </div>
                  <div className="flex flex-col gap-3">
                    {calendar.weeks.map((week) => (
                      <div
                        key={week.index}
                        className="rounded-md border p-2"
                      >
                        <p className="mb-1 text-xs font-medium text-muted-foreground">
                          {UI_MESSAGES.calendarWeekColumn} {week.index}:{' '}
                          {week.start} → {week.end}
                        </p>
                        <div className="flex flex-wrap gap-1">
                          {week.days.map((day) => (
                            <Badge
                              key={day.date}
                              variant={day.isHoliday ? 'destructive' : 'secondary'}
                            >
                              {day.weekLabel}
                            </Badge>
                          ))}
                        </div>
                      </div>
                    ))}
                  </div>
                </>
              ) : (
                <p className="flex items-center gap-2 text-sm text-muted-foreground">
                  <CalendarDays className="size-4" />
                  {UI_MESSAGES.calendarNoPreview}
                </p>
              )}
            </CardContent>
          </Card>

          {result ? <ExportResultPanel result={result} /> : null}
        </>
      ) : null}
    </section>
  );
}
