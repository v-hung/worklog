import { useCallback, useState } from 'react';
import { APP_ERROR_MESSAGES } from '@/constants/ui';
import type { EmployeeMapping } from '@/models/generated/bindings';
import { mapAppError } from '@/services/errorMapper';
import {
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
  dirty: boolean;
  error: string | null;
  fieldErrors: MappingFieldError[];
  clearError: () => void;
  loadMappings: () => Promise<void>;
  setMappings: (mappings: EmployeeMapping[]) => void;
  addMapping: (mapping: EmployeeMapping) => void;
  updateMapping: (index: number, mapping: EmployeeMapping) => void;
  removeMapping: (index: number) => void;
  saveMappings: () => Promise<boolean>;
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
        reason: 'Tên viết tắt không được để trống.',
      });
    } else {
      if (Array.from(shortName).length > MAX_SHORT_NAME_LENGTH) {
        errors.push({
          index,
          field: 'shortName',
          reason: `Tên viết tắt vượt quá ${MAX_SHORT_NAME_LENGTH} ký tự cho phép của tên sheet.`,
        });
      }
      if (INVALID_SHEET_CHARS.test(shortName)) {
        errors.push({
          index,
          field: 'shortName',
          reason:
            'Tên viết tắt chứa ký tự không hợp lệ cho tên sheet (\\ / ? * [ ] :).',
        });
      }
      if (shortName.startsWith("'") || shortName.endsWith("'")) {
        errors.push({
          index,
          field: 'shortName',
          reason:
            'Tên viết tắt không được bắt đầu hoặc kết thúc bằng dấu nháy đơn.',
        });
      }
      const key = shortName.toLowerCase();
      const firstIndex = seenShortNames.get(key);
      if (firstIndex !== undefined) {
        errors.push({
          index,
          field: 'shortName',
          reason: `Tên viết tắt bị trùng với bản ghi ${firstIndex + 1} (không phân biệt hoa thường).`,
        });
      } else {
        seenShortNames.set(key, index);
      }
    }

    if (!fullName) {
      errors.push({
        index,
        field: 'fullName',
        reason: 'Tên thật không được để trống.',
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
  const [dirty, setDirty] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [fieldErrors, setFieldErrors] = useState<MappingFieldError[]>([]);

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
  }, []);

  const addMapping = useCallback((mapping: EmployeeMapping): void => {
    setMappingState((current) => [...current, mapping]);
    setDirty(true);
    setFieldErrors([]);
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

  return {
    mappings,
    loading,
    saving,
    dirty,
    error,
    fieldErrors,
    clearError,
    loadMappings,
    setMappings,
    addMapping,
    updateMapping,
    removeMapping,
    saveMappings,
  };
}
