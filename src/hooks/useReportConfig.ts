import { useCallback, useState } from 'react';
import { APP_ERROR_MESSAGES, UI_MESSAGES } from '@/constants/ui';
import type {
  AppDefaults,
  ExportResult,
  HolidayConfig,
  MonthlyReportConfig_Deserialize,
  ReportCalendar,
} from '@/models/generated/bindings';
import { mapAppError } from '@/services/errorMapper';
import {
  exportExcelReport,
  getAppDefaults,
  previewReportCalendar,
  saveHolidayConfig,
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
  if (month < 1 || month > 12) {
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
    errors.push('Năm báo cáo phải trong khoảng 2000..9999.');
  }
  if (!Number.isInteger(config.month) || config.month < 1 || config.month > 12) {
    errors.push('Tháng báo cáo phải trong khoảng 1..12.');
  }
  if (!isValidIsoDate(config.periodStart)) {
    errors.push('Ngày bắt đầu kỳ không hợp lệ.');
  }
  if (!isValidIsoDate(config.periodEnd)) {
    errors.push('Ngày kết thúc kỳ không hợp lệ.');
  }
  if (
    isValidIsoDate(config.periodStart) &&
    isValidIsoDate(config.periodEnd) &&
    config.periodStart > config.periodEnd
  ) {
    errors.push('Ngày bắt đầu kỳ phải nhỏ hơn hoặc bằng ngày kết thúc.');
  }
  if (!Number.isFinite(config.standardDays) || config.standardDays < 1) {
    errors.push('Số ngày chuẩn phải lớn hơn hoặc bằng 1.');
  }
  if (
    !Number.isFinite(config.standardDailyHours) ||
    config.standardDailyHours <= 0
  ) {
    errors.push('Giờ chuẩn/ngày phải là số lớn hơn 0.');
  }
  for (const holiday of config.holidays) {
    if (!isValidIsoDate(holiday)) {
      errors.push(`Ngày lễ không hợp lệ: ${holiday}`);
    }
  }
  if (!isValidIsoDate(config.exportDate)) {
    errors.push('Ngày xuất báo cáo không hợp lệ.');
  }
  if (requireOutputDir && !config.outputDir.trim()) {
    errors.push('Thư mục đích không được để trống.');
  }
  return errors;
}

function initialConfigFromDefaults(
  defaults: AppDefaults,
): MonthlyReportConfig_Deserialize {
  const datePart = isValidIsoDate(defaults.exportDate)
    ? defaults.exportDate
    : new Date().toISOString().slice(0, 10);
  const year = Number(datePart.slice(0, 4));
  const month = Number(datePart.slice(5, 7));
  const days = daysInMonth(year, month) || 30;
  return {
    year,
    month,
    periodStart: isoDate(year, month, 1),
    periodEnd: isoDate(year, month, days),
    standardDays: days,
    standardDailyHours: defaults.standardDailyHours,
    holidays: [...defaults.holidays],
    outputDir: defaults.defaultOutputDir,
    templatePath: defaults.templatePath || null,
    exportDate: datePart,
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
  savingHolidays: boolean;
  error: string | null;
  errorCode: string | null;
  clearError: () => void;
  loadDefaults: () => Promise<void>;
  changeMonth: (year: number, month: number) => void;
  updateConfig: (patch: Partial<MonthlyReportConfig_Deserialize>) => void;
  setHolidays: (holidays: string[]) => void;
  previewCalendar: () => Promise<ReportCalendar | undefined>;
  exportReport: () => Promise<ExportResult | undefined>;
  saveHolidays: () => Promise<HolidayConfig | undefined>;
}

export function useReportConfig(): UseReportConfigResult {
  const [defaults, setDefaults] = useState<AppDefaults | null>(null);
  const [config, setConfig] = useState<MonthlyReportConfig_Deserialize | null>(
    null,
  );
  const [calendar, setCalendar] = useState<ReportCalendar | null>(null);
  const [result, setResult] = useState<ExportResult | null>(null);
  const [loading, setLoading] = useState(false);
  const [previewing, setPreviewing] = useState(false);
  const [exporting, setExporting] = useState(false);
  const [savingHolidays, setSavingHolidays] = useState(false);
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
      const loaded = await getAppDefaults();
      setDefaults(loaded);
      setConfig(initialConfigFromDefaults(loaded));
      setCalendar(null);
      setResult(null);
    } catch (caught) {
      applyError(caught);
    } finally {
      setLoading(false);
    }
  }, [applyError]);

  const changeMonth = useCallback((year: number, month: number) => {
    setConfig((current) => {
      if (!current) {
        return current;
      }
      const days = daysInMonth(year, month);
      if (days === 0) {
        return current;
      }
      return {
        ...current,
        year,
        month,
        periodStart: isoDate(year, month, 1),
        periodEnd: isoDate(year, month, days),
        standardDays: days,
      };
    });
    setCalendar(null);
  }, []);

  const updateConfig = useCallback(
    (patch: Partial<MonthlyReportConfig_Deserialize>) => {
      setConfig((current) => (current ? { ...current, ...patch } : current));
    },
    [],
  );

  const setHolidays = useCallback((holidays: string[]) => {
    setConfig((current) =>
      current ? { ...current, holidays: [...holidays] } : current,
    );
  }, []);

  const previewCalendar = useCallback(async () => {
    if (!config) {
      setError(UI_MESSAGES.reportNoConfig);
      return undefined;
    }
    const validationErrors = validateReportConfig(config, false);
    if (validationErrors.length > 0) {
      setError(APP_ERROR_MESSAGES.INVALID_REPORT_CONFIG);
      setErrorCode('INVALID_REPORT_CONFIG');
      return undefined;
    }
    setPreviewing(true);
    setError(null);
    setErrorCode(null);
    try {
      const preview = await previewReportCalendar(config);
      setCalendar(preview);
      return preview;
    } catch (caught) {
      applyError(caught);
      return undefined;
    } finally {
      setPreviewing(false);
    }
  }, [applyError, config]);

  const exportReport = useCallback(async () => {
    if (!config) {
      setError(UI_MESSAGES.reportNoConfig);
      return undefined;
    }
    const validationErrors = validateReportConfig(config, true);
    if (validationErrors.length > 0) {
      setError(APP_ERROR_MESSAGES.INVALID_REPORT_CONFIG);
      setErrorCode('INVALID_REPORT_CONFIG');
      return undefined;
    }
    setExporting(true);
    setError(null);
    setErrorCode(null);
    try {
      const exported = await exportExcelReport(config);
      setResult(exported);
      return exported;
    } catch (caught) {
      // Keep the current config/calendar/result state intact on failure.
      applyError(caught);
      return undefined;
    } finally {
      setExporting(false);
    }
  }, [applyError, config]);

  const saveHolidays = useCallback(async () => {
    if (!config) {
      setError(UI_MESSAGES.reportNoConfig);
      return undefined;
    }
    const holidayConfig: HolidayConfig = { holidays: config.holidays };
    setSavingHolidays(true);
    setError(null);
    setErrorCode(null);
    try {
      const saved = await saveHolidayConfig(holidayConfig);
      setConfig((current) =>
        current ? { ...current, holidays: [...saved.holidays] } : current,
      );
      return saved;
    } catch (caught) {
      applyError(caught);
      return undefined;
    } finally {
      setSavingHolidays(false);
    }
  }, [applyError, config]);

  return {
    defaults,
    config,
    calendar,
    result,
    loading,
    previewing,
    exporting,
    savingHolidays,
    error,
    errorCode,
    clearError,
    loadDefaults,
    changeMonth,
    updateConfig,
    setHolidays,
    previewCalendar,
    exportReport,
    saveHolidays,
  };
}
