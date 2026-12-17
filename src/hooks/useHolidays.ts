import { useCallback, useState } from 'react';
import { SETTINGS_MESSAGES } from '@/constants/settings';
import { APP_ERROR_MESSAGES } from '@/constants/ui';
import type {
  CsvExportResult,
  Holiday,
  HolidayConfig,
} from '@/models/generated/bindings';
import { formatCsvRowErrors, mapAppError } from '@/services/errorMapper';
import {
  exportHolidaysCsv,
  importHolidaysCsv,
  listHolidays,
  saveHolidays,
} from '@/services/ipc';

const ISO_DATE_PATTERN = /^(\d{4})-(\d{2})-(\d{2})$/;

export interface HolidayFieldError {
  index: number;
  field: string;
  reason: string;
}

export interface UseHolidaysResult {
  holidays: Holiday[];
  loading: boolean;
  saving: boolean;
  importing: boolean;
  exporting: boolean;
  dirty: boolean;
  error: string | null;
  fieldErrors: HolidayFieldError[];
  csvErrors: string[];
  clearError: () => void;
  loadHolidays: () => Promise<void>;
  setHolidays: (holidays: Holiday[]) => void;
  addHoliday: (holiday: Holiday) => void;
  updateHoliday: (index: number, holiday: Holiday) => void;
  removeHoliday: (index: number) => void;
  saveHolidays: () => Promise<boolean>;
  importHolidaysCsv: (path: string) => Promise<boolean>;
  exportHolidaysCsv: (path: string) => Promise<CsvExportResult | undefined>;
}

export function isValidStrictIsoDate(value: string): boolean {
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
  const days = new Date(Date.UTC(year, month, 0)).getUTCDate();
  return day >= 1 && day <= days;
}

export function validateHolidaysClient(
  holidays: Holiday[],
): HolidayFieldError[] {
  const errors: HolidayFieldError[] = [];
  const seenDates = new Map<string, number>();

  holidays.forEach((holiday, index) => {
    const date = holiday.date.trim();
    const name = holiday.name.trim();
    if (!isValidStrictIsoDate(date)) {
      errors.push({
        index,
        field: 'date',
        reason: SETTINGS_MESSAGES.validation.holidayDateInvalid,
      });
    } else {
      const firstIndex = seenDates.get(date);
      if (firstIndex !== undefined) {
        errors.push({
          index,
          field: 'date',
          reason: SETTINGS_MESSAGES.validation.holidayDateDuplicate(firstIndex),
        });
      } else {
        seenDates.set(date, index);
      }
    }
    if (!name) {
      errors.push({
        index,
        field: 'name',
        reason: SETTINGS_MESSAGES.validation.holidayNameRequired,
      });
    }
  });

  return errors;
}

export function parseHolidayFieldErrors(details: unknown): HolidayFieldError[] {
  if (!Array.isArray(details)) {
    return [];
  }
  const errors: HolidayFieldError[] = [];
  for (const item of details) {
    if (
      typeof item === 'object' &&
      item !== null &&
      typeof (item as { index?: unknown }).index === 'number' &&
      typeof (item as { field?: unknown }).field === 'string' &&
      typeof (item as { reason?: unknown }).reason === 'string'
    ) {
      errors.push({
        index: (item as { index: number }).index,
        field: (item as { field: string }).field,
        reason: (item as { reason: string }).reason,
      });
    }
  }
  return errors;
}

function toHolidayConfig(holidays: Holiday[]): HolidayConfig {
  return { version: 2, holidays };
}

export function useHolidays(): UseHolidaysResult {
  const [holidays, setHolidayState] = useState<Holiday[]>([]);
  const [loading, setLoading] = useState(false);
  const [saving, setSaving] = useState(false);
  const [importing, setImporting] = useState(false);
  const [exporting, setExporting] = useState(false);
  const [dirty, setDirty] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [fieldErrors, setFieldErrors] = useState<HolidayFieldError[]>([]);
  const [csvErrors, setCsvErrors] = useState<string[]>([]);

  const clearError = useCallback(() => {
    setError(null);
  }, []);

  const loadHolidays = useCallback(async (): Promise<void> => {
    setLoading(true);
    setError(null);
    try {
      const config = await listHolidays();
      setHolidayState(config.holidays);
      setFieldErrors([]);
      setCsvErrors([]);
      setDirty(false);
    } catch (caught) {
      const mapped = mapAppError(caught);
      setError(mapped.message);
    } finally {
      setLoading(false);
    }
  }, []);

  const setHolidays = useCallback((next: Holiday[]): void => {
    setHolidayState(next);
    setDirty(true);
    setFieldErrors([]);
    setCsvErrors([]);
  }, []);

  const addHoliday = useCallback((holiday: Holiday): void => {
    setHolidayState((current) => [...current, holiday]);
    setDirty(true);
    setFieldErrors([]);
    setCsvErrors([]);
  }, []);

  const updateHoliday = useCallback(
    (index: number, holiday: Holiday): void => {
      setHolidayState((current) =>
        current.map((item, itemIndex) =>
          itemIndex === index ? holiday : item,
        ),
      );
      setDirty(true);
      setFieldErrors([]);
    },
    [],
  );

  const removeHoliday = useCallback((index: number): void => {
    setHolidayState((current) =>
      current.filter((_, itemIndex) => itemIndex !== index),
    );
    setDirty(true);
    setFieldErrors([]);
  }, []);

  const saveHolidaysAction = useCallback(async (): Promise<boolean> => {
    const validationErrors = validateHolidaysClient(holidays);
    if (validationErrors.length > 0) {
      setFieldErrors(validationErrors);
      setError(APP_ERROR_MESSAGES.HOLIDAY_CONFIG_INVALID);
      return false;
    }

    setSaving(true);
    setError(null);
    setFieldErrors([]);
    try {
      const saved = await saveHolidays(toHolidayConfig(holidays));
      setHolidayState(saved.holidays);
      setCsvErrors([]);
      setDirty(false);
      return true;
    } catch (caught) {
      const mapped = mapAppError(caught);
      setError(mapped.message);
      if (mapped.code === 'HOLIDAY_CONFIG_INVALID') {
        setFieldErrors(parseHolidayFieldErrors(mapped.details));
      }
      return false;
    } finally {
      setSaving(false);
    }
  }, [holidays]);

  const importHolidaysCsvAction = useCallback(
    async (path: string): Promise<boolean> => {
      setImporting(true);
      setError(null);
      setFieldErrors([]);
      setCsvErrors([]);
      try {
        const imported = await importHolidaysCsv(path);
        setHolidayState(imported.holidays);
        setDirty(false);
        return true;
      } catch (caught) {
        const mapped = mapAppError(caught);
        setError(mapped.message);
        if (
          mapped.code === 'CSV_IMPORT_INVALID' ||
          mapped.code === 'HOLIDAY_CONFIG_INVALID'
        ) {
          setCsvErrors(formatCsvRowErrors(mapped.details));
        }
        return false;
      } finally {
        setImporting(false);
      }
    },
    [],
  );

  const exportHolidaysCsvAction = useCallback(
    async (path: string): Promise<CsvExportResult | undefined> => {
      setExporting(true);
      setError(null);
      setCsvErrors([]);
      try {
        return await exportHolidaysCsv(path, holidays);
      } catch (caught) {
        const mapped = mapAppError(caught);
        setError(mapped.message);
        return undefined;
      } finally {
        setExporting(false);
      }
    },
    [holidays],
  );

  return {
    holidays,
    loading,
    saving,
    importing,
    exporting,
    dirty,
    error,
    fieldErrors,
    csvErrors,
    clearError,
    loadHolidays,
    setHolidays,
    addHoliday,
    updateHoliday,
    removeHoliday,
    saveHolidays: saveHolidaysAction,
    importHolidaysCsv: importHolidaysCsvAction,
    exportHolidaysCsv: exportHolidaysCsvAction,
  };
}
