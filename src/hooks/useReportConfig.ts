import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  APP_ERROR_MESSAGES,
  REPORT_VALIDATION_MESSAGES,
  UI_MESSAGES,
} from '@/constants/ui';
import { useTimelogSession } from '@/context/TimelogSessionContext';
import type {
  AppDefaults,
  ExportResult,
  MonthlyReportConfig_Deserialize,
  ReportCalendar,
} from '@/models/generated/bindings';
import type { DateRange } from '@/models/ui';
import { mapAppError } from '@/services/errorMapper';
import {
  exportExcelReport,
  getAppDefaults,
  listHolidays,
  previewReportCalendar,
} from '@/services/ipc';

const ISO_DATE_PATTERN = /^(\d{4})-(\d{2})-(\d{2})$/;

export function daysInMonth(year: number, month: number): number {
  if (!Number.isInteger(year) || !Number.isInteger(month) || month < 1 || month > 12) {
    return 0;
  }
  return new Date(Date.UTC(year, month, 0)).getUTCDate();
}

export function isoDate(year: number, month: number, day: number): string {
  return `${String(year).padStart(4, '0')}-${String(month).padStart(2, '0')}-${String(day).padStart(2, '0')}`;
}

export function isValidIsoDate(value: string): boolean {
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
  const days = daysInMonth(year, month);
  return day >= 1 && day <= days;
}

export function validateReportConfig(
  config: MonthlyReportConfig_Deserialize,
  requireOutputDir: boolean,
): string[] {
  const errors: string[] = [];
  if (!Number.isInteger(config.year) || config.year < 2000 || config.year > 9999) {
    errors.push(REPORT_VALIDATION_MESSAGES.yearRange);
  }
  if (!Number.isInteger(config.month) || config.month < 1 || config.month > 12) {
    errors.push(REPORT_VALIDATION_MESSAGES.monthRange);
  }
  if (!isValidIsoDate(config.periodStart)) {
    errors.push(REPORT_VALIDATION_MESSAGES.periodStartInvalid);
  }
  if (!isValidIsoDate(config.periodEnd)) {
    errors.push(REPORT_VALIDATION_MESSAGES.periodEndInvalid);
  }
  if (
    isValidIsoDate(config.periodStart) &&
    isValidIsoDate(config.periodEnd) &&
    config.periodStart > config.periodEnd
  ) {
    errors.push(REPORT_VALIDATION_MESSAGES.periodReversed);
  }
  if (
    !Number.isFinite(config.standardDailyHours) ||
    config.standardDailyHours <= 0
  ) {
    errors.push(REPORT_VALIDATION_MESSAGES.standardDailyHoursPositive);
  }
  for (const holiday of config.holidays) {
    if (!isValidIsoDate(holiday)) {
      errors.push(REPORT_VALIDATION_MESSAGES.holidayDateInvalid(holiday));
    }
  }
  if (requireOutputDir && !config.outputDir.trim()) {
    errors.push(REPORT_VALIDATION_MESSAGES.outputDirRequired);
  }
  return errors;
}

function resolveYearMonth(
  start: string,
  defaults: AppDefaults,
): { year: number; month: number } {
  const source = isValidIsoDate(start)
    ? start
    : isValidIsoDate(defaults.exportDate)
      ? defaults.exportDate
      : new Date().toISOString().slice(0, 10);
  return {
    year: Number(source.slice(0, 4)),
    month: Number(source.slice(5, 7)),
  };
}

function buildReportConfig(
  defaults: AppDefaults,
  dateRange: DateRange,
  holidays: string[],
): MonthlyReportConfig_Deserialize {
  const { year, month } = resolveYearMonth(dateRange.start, defaults);
  return {
    year,
    month,
    periodStart: dateRange.start,
    periodEnd: dateRange.end,
    standardDailyHours: defaults.standardDailyHours,
    holidays: [...holidays],
    outputDir: defaults.defaultOutputDir,
    templatePath: defaults.templatePath || null,
  };
}

export interface UseReportConfigResult {
  defaults: AppDefaults | null;
  config: MonthlyReportConfig_Deserialize | null;
  calendar: ReportCalendar | null;
  result: ExportResult | null;
  loading: boolean;
  previewing: boolean;
  exporting: boolean;
  error: string | null;
  errorCode: string | null;
  clearError: () => void;
  loadDefaults: () => Promise<void>;
  previewCalendar: () => Promise<ReportCalendar | undefined>;
  exportReport: (outputDir?: string) => Promise<ExportResult | undefined>;
}

export function useReportConfig(): UseReportConfigResult {
  const { dateRange } = useTimelogSession();
  const dateRangeRef = useRef(dateRange);
  dateRangeRef.current = dateRange;
  const [defaults, setDefaults] = useState<AppDefaults | null>(null);
  const [holidays, setHolidays] = useState<string[]>([]);
  const [config, setConfig] = useState<MonthlyReportConfig_Deserialize | null>(
    null,
  );
  const [calendar, setCalendar] = useState<ReportCalendar | null>(null);
  const [result, setResult] = useState<ExportResult | null>(null);
  const [loading, setLoading] = useState(false);
  const [previewing, setPreviewing] = useState(false);
  const [exporting, setExporting] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [errorCode, setErrorCode] = useState<string | null>(null);

  const clearError = useCallback(() => {
    setError(null);
    setErrorCode(null);
  }, []);

  const applyError = useCallback((caught: unknown) => {
    const mapped = mapAppError(caught);
    setError(mapped.message);
    setErrorCode(mapped.code ?? null);
  }, []);

  const loadDefaults = useCallback(async () => {
    setLoading(true);
    setError(null);
    setErrorCode(null);
    try {
      const [loadedDefaults, holidayConfig] = await Promise.all([
        getAppDefaults(),
        listHolidays(),
      ]);
      const holidayDates = holidayConfig.holidays.map((holiday) => holiday.date);
      setDefaults(loadedDefaults);
      setHolidays(holidayDates);
      setConfig(
        buildReportConfig(loadedDefaults, dateRangeRef.current, holidayDates),
      );
      setCalendar(null);
      setResult(null);
    } catch (caught) {
      applyError(caught);
    } finally {
      setLoading(false);
    }
  }, [applyError]);

  // Keep the working config synchronized with the session date range.
  useEffect(() => {
    if (!defaults) {
      return;
    }
    setConfig(buildReportConfig(defaults, dateRange, holidays));
  }, [dateRange, defaults, holidays]);

  const currentConfig = useMemo(() => {
    if (!defaults) {
      return config;
    }
    return buildReportConfig(defaults, dateRange, holidays);
  }, [config, dateRange, defaults, holidays]);

  const previewCalendar = useCallback(async () => {
    if (!currentConfig) {
      setError(UI_MESSAGES.reportNoConfig);
      return undefined;
    }
    const validationErrors = validateReportConfig(currentConfig, false);
    if (validationErrors.length > 0) {
      setError(APP_ERROR_MESSAGES.INVALID_REPORT_CONFIG);
      setErrorCode('INVALID_REPORT_CONFIG');
      return undefined;
    }
    setPreviewing(true);
    setError(null);
    setErrorCode(null);
    try {
      const preview = await previewReportCalendar(currentConfig);
      setConfig(currentConfig);
      setCalendar(preview);
      return preview;
    } catch (caught) {
      applyError(caught);
      return undefined;
    } finally {
      setPreviewing(false);
    }
  }, [applyError, currentConfig]);

  const exportReport = useCallback(
    async (outputDir?: string) => {
      if (!defaults || !currentConfig) {
        setError(UI_MESSAGES.reportNoConfig);
        return undefined;
      }
      const targetDir = outputDir ?? currentConfig.outputDir;
      const validationErrors = validateReportConfig(
        { ...currentConfig, outputDir: targetDir },
        true,
      );
      if (validationErrors.length > 0) {
        setError(APP_ERROR_MESSAGES.INVALID_REPORT_CONFIG);
        setErrorCode('INVALID_REPORT_CONFIG');
        return undefined;
      }
      setExporting(true);
      setError(null);
      setErrorCode(null);
      try {
        // Holidays are read from Settings right before export.
        const latestHolidays = await listHolidays();
        const exportConfig = {
          ...buildReportConfig(
            defaults,
            dateRange,
            latestHolidays.holidays.map((holiday) => holiday.date),
          ),
          outputDir: targetDir,
        };
        const exported = await exportExcelReport(exportConfig);
        setConfig(exportConfig);
        setResult(exported);
        return exported;
      } catch (caught) {
        // Keep the current config/calendar/result state intact on failure.
        applyError(caught);
        return undefined;
      } finally {
        setExporting(false);
      }
    },
    [applyError, currentConfig, dateRange, defaults],
  );

  return {
    defaults,
    config: currentConfig,
    calendar,
    result,
    loading,
    previewing,
    exporting,
    error,
    errorCode,
    clearError,
    loadDefaults,
    previewCalendar,
    exportReport,
  };
}
