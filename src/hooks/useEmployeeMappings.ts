import { useCallback, useState } from 'react';
import { SETTINGS_MESSAGES } from '@/constants/settings';
import { APP_ERROR_MESSAGES } from '@/constants/ui';
import type {
  CsvExportResult,
  EmployeeMapping,
} from '@/models/generated/bindings';
import { formatCsvRowErrors, mapAppError } from '@/services/errorMapper';
import {
  exportEmployeeMappingsCsv,
  importEmployeeMappingsCsv,
  listEmployeeMappings,
  saveEmployeeMappings,
} from '@/services/ipc';

const INVALID_SHEET_CHARS = /[\\/?*\[\]:]/;
const MAX_SHORT_NAME_LENGTH = 21;

export interface MappingFieldError {
  index: number;
  field: string;
  reason: string;
}

export interface UseEmployeeMappingsResult {
  mappings: EmployeeMapping[];
  loading: boolean;
  saving: boolean;
  importing: boolean;
  exporting: boolean;
  dirty: boolean;
  error: string | null;
  fieldErrors: MappingFieldError[];
  csvErrors: string[];
  clearError: () => void;
  loadMappings: () => Promise<void>;
  setMappings: (mappings: EmployeeMapping[]) => void;
  addMapping: (mapping: EmployeeMapping) => void;
  updateMapping: (index: number, mapping: EmployeeMapping) => void;
  removeMapping: (index: number) => void;
  saveMappings: () => Promise<boolean>;
  importMappingsCsv: (path: string) => Promise<boolean>;
  exportMappingsCsv: (path: string) => Promise<CsvExportResult | undefined>;
}

/**
 * Validate mappings on the client before calling the backend save command.
 * Mirrors the backend `employee_store::validate_mappings` rules.
 */
export function validateMappingsClient(
  mappings: EmployeeMapping[],
): MappingFieldError[] {
  const errors: MappingFieldError[] = [];
  const seenShortNames = new Map<string, number>();

  mappings.forEach((mapping, index) => {
    const shortName = mapping.shortName.trim();
    const fullName = mapping.fullName.trim();

    if (!shortName) {
      errors.push({
        index,
        field: 'shortName',
        reason: SETTINGS_MESSAGES.validation.shortNameRequired,
      });
    } else {
      if (Array.from(shortName).length > MAX_SHORT_NAME_LENGTH) {
        errors.push({
          index,
          field: 'shortName',
          reason: SETTINGS_MESSAGES.validation.shortNameTooLong(
            MAX_SHORT_NAME_LENGTH,
          ),
        });
      }
      if (INVALID_SHEET_CHARS.test(shortName)) {
        errors.push({
          index,
          field: 'shortName',
          reason: SETTINGS_MESSAGES.validation.shortNameForbiddenChars,
        });
      }
      if (shortName.startsWith("'") || shortName.endsWith("'")) {
        errors.push({
          index,
          field: 'shortName',
          reason: SETTINGS_MESSAGES.validation.shortNameQuotes,
        });
      }
      const key = shortName.toLowerCase();
      const firstIndex = seenShortNames.get(key);
      if (firstIndex !== undefined) {
        errors.push({
          index,
          field: 'shortName',
          reason: SETTINGS_MESSAGES.validation.shortNameDuplicate(firstIndex),
        });
      } else {
        seenShortNames.set(key, index);
      }
    }

    if (!fullName) {
      errors.push({
        index,
        field: 'fullName',
        reason: SETTINGS_MESSAGES.validation.fullNameRequired,
      });
    }
  });

  return errors;
}

export function parseMappingFieldErrors(details: unknown): MappingFieldError[] {
  if (!Array.isArray(details)) {
    return [];
  }
  const errors: MappingFieldError[] = [];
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

export function useEmployeeMappings(): UseEmployeeMappingsResult {
  const [mappings, setMappingState] = useState<EmployeeMapping[]>([]);
  const [loading, setLoading] = useState(false);
  const [saving, setSaving] = useState(false);
  const [importing, setImporting] = useState(false);
  const [exporting, setExporting] = useState(false);
  const [dirty, setDirty] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [fieldErrors, setFieldErrors] = useState<MappingFieldError[]>([]);
  const [csvErrors, setCsvErrors] = useState<string[]>([]);

  const clearError = useCallback(() => {
    setError(null);
  }, []);

  const loadMappings = useCallback(async (): Promise<void> => {
    setLoading(true);
    setError(null);
    try {
      const list = await listEmployeeMappings();
      setMappingState(list);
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

  const setMappings = useCallback((next: EmployeeMapping[]): void => {
    setMappingState(next);
    setDirty(true);
    setFieldErrors([]);
    setCsvErrors([]);
  }, []);

  const addMapping = useCallback((mapping: EmployeeMapping): void => {
    setMappingState((current) => [...current, mapping]);
    setDirty(true);
    setFieldErrors([]);
    setCsvErrors([]);
  }, []);

  const updateMapping = useCallback(
    (index: number, mapping: EmployeeMapping): void => {
      setMappingState((current) =>
        current.map((item, itemIndex) =>
          itemIndex === index ? mapping : item,
        ),
      );
      setDirty(true);
      setFieldErrors([]);
    },
    [],
  );

  const removeMapping = useCallback((index: number): void => {
    setMappingState((current) => current.filter((_, itemIndex) => itemIndex !== index));
    setDirty(true);
    setFieldErrors([]);
  }, []);

  const saveMappings = useCallback(async (): Promise<boolean> => {
    const validationErrors = validateMappingsClient(mappings);
    if (validationErrors.length > 0) {
      setFieldErrors(validationErrors);
      setError(APP_ERROR_MESSAGES.MAPPING_INVALID);
      return false;
    }

    setSaving(true);
    setError(null);
    setFieldErrors([]);
    try {
      const saved = await saveEmployeeMappings(mappings);
      setMappingState(saved);
      setCsvErrors([]);
      setDirty(false);
      return true;
    } catch (caught) {
      const mapped = mapAppError(caught);
      setError(mapped.message);
      if (mapped.code === 'MAPPING_INVALID') {
        setFieldErrors(parseMappingFieldErrors(mapped.details));
      }
      return false;
    } finally {
      setSaving(false);
    }
  }, [mappings]);

  const importMappingsCsv = useCallback(
    async (path: string): Promise<boolean> => {
      setImporting(true);
      setError(null);
      setFieldErrors([]);
      setCsvErrors([]);
      try {
        const imported = await importEmployeeMappingsCsv(path);
        setMappingState(imported);
        setDirty(false);
        return true;
      } catch (caught) {
        const mapped = mapAppError(caught);
        setError(mapped.message);
        if (mapped.code === 'CSV_IMPORT_INVALID') {
          setCsvErrors(formatCsvRowErrors(mapped.details));
        }
        return false;
      } finally {
        setImporting(false);
      }
    },
    [],
  );

  const exportMappingsCsv = useCallback(
    async (path: string): Promise<CsvExportResult | undefined> => {
      setExporting(true);
      setError(null);
      setCsvErrors([]);
      try {
        return await exportEmployeeMappingsCsv(path, mappings);
      } catch (caught) {
        const mapped = mapAppError(caught);
        setError(mapped.message);
        return undefined;
      } finally {
        setExporting(false);
      }
    },
    [mappings],
  );

  return {
    mappings,
    loading,
    saving,
    importing,
    exporting,
    dirty,
    error,
    fieldErrors,
    csvErrors,
    clearError,
    loadMappings,
    setMappings,
    addMapping,
    updateMapping,
    removeMapping,
    saveMappings,
    importMappingsCsv,
    exportMappingsCsv,
  };
}
