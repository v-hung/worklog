import { act, renderHook } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { APP_ERROR_MESSAGES } from '@/constants/ui';
import type { EmployeeMapping } from '@/models/generated/bindings';

const ipcMocks = vi.hoisted(() => ({
  listEmployeeMappings: vi.fn(),
  saveEmployeeMappings: vi.fn(),
  importEmployeeMappingsCsv: vi.fn(),
  exportEmployeeMappingsCsv: vi.fn(),
}));

vi.mock('@/services/ipc', () => ipcMocks);

import {
  parseMappingFieldErrors,
  useEmployeeMappings,
  validateMappingsClient,
} from '@/hooks/useEmployeeMappings';

const initialMappings: EmployeeMapping[] = [
  { shortName: 'HungNV', fullName: 'Nguyen Viet Hung', role: 'SE' },
  { shortName: 'AnhQTV', fullName: 'Tran Quoc Anh', role: '' },
];

describe('hooks/useEmployeeMappings', () => {
  beforeEach(() => {
    ipcMocks.listEmployeeMappings.mockReset();
    ipcMocks.saveEmployeeMappings.mockReset();
    ipcMocks.importEmployeeMappingsCsv.mockReset();
    ipcMocks.exportEmployeeMappingsCsv.mockReset();
  });

  it('loads mappings and clears the dirty flag', async () => {
    ipcMocks.listEmployeeMappings.mockResolvedValue(initialMappings);
    const { result } = renderHook(() => useEmployeeMappings());

    await act(async () => {
      await result.current.loadMappings();
    });

    expect(ipcMocks.listEmployeeMappings).toHaveBeenCalledTimes(1);
    expect(result.current.mappings).toEqual(initialMappings);
    expect(result.current.loading).toBe(false);
    expect(result.current.error).toBeNull();
    expect(result.current.dirty).toBe(false);
    expect(result.current.fieldErrors).toEqual([]);
    expect(result.current.csvErrors).toEqual([]);
  });

  it('maps load errors without throwing', async () => {
    ipcMocks.listEmployeeMappings.mockRejectedValue({
      code: 'CONFIG_IO_ERROR',
      message: 'raw backend message',
    });
    const { result } = renderHook(() => useEmployeeMappings());

    await act(async () => {
      await result.current.loadMappings();
    });

    expect(result.current.mappings).toEqual([]);
    expect(result.current.error).toBe(APP_ERROR_MESSAGES.CONFIG_IO_ERROR);
    expect(result.current.loading).toBe(false);
  });

  it('supports inline add, update and remove operations and marks dirty', () => {
    const { result } = renderHook(() => useEmployeeMappings());

    act(() => {
      result.current.addMapping({ shortName: 'A', fullName: 'User A', role: '' });
    });
    expect(result.current.mappings).toHaveLength(1);
    expect(result.current.dirty).toBe(true);

    act(() => {
      result.current.updateMapping(0, {
        shortName: 'B',
        fullName: 'User B',
        role: 'QA',
      });
    });
    expect(result.current.mappings[0]).toEqual({
      shortName: 'B',
      fullName: 'User B',
      role: 'QA',
    });
    expect(result.current.dirty).toBe(true);

    act(() => {
      result.current.removeMapping(0);
    });
    expect(result.current.mappings).toEqual([]);
    expect(result.current.dirty).toBe(true);
  });

  it('validates empty, duplicate, forbidden characters and length before calling save', async () => {
    const { result } = renderHook(() => useEmployeeMappings());
    act(() => {
      result.current.setMappings([
        { shortName: '  ', fullName: 'User 1', role: '' },
        { shortName: 'Dup', fullName: 'User 2', role: '' },
        { shortName: 'dup', fullName: '', role: '' },
        { shortName: 'Bad/Name', fullName: 'User 3', role: '' },
        { shortName: "'Quoted", fullName: 'User 4', role: '' },
        { shortName: 'A'.repeat(22), fullName: 'User 5', role: '' },
      ]);
    });
    expect(result.current.dirty).toBe(true);

    let success = true;
    await act(async () => {
      success = await result.current.saveMappings();
    });

    expect(success).toBe(false);
    expect(ipcMocks.saveEmployeeMappings).not.toHaveBeenCalled();
    expect(result.current.error).toBe(APP_ERROR_MESSAGES.MAPPING_INVALID);
    const fields = result.current.fieldErrors.map((error) => ({
      index: error.index,
      field: error.field,
    }));
    expect(fields).toContainEqual({ index: 0, field: 'shortName' });
    expect(fields).toContainEqual({ index: 2, field: 'shortName' });
    expect(fields).toContainEqual({ index: 2, field: 'fullName' });
    expect(fields).toContainEqual({ index: 3, field: 'shortName' });
    expect(fields).toContainEqual({ index: 4, field: 'shortName' });
    expect(fields).toContainEqual({ index: 5, field: 'shortName' });
    expect(
      result.current.fieldErrors.every((error) => error.reason.trim().length > 0),
    ).toBe(true);
    // The working list is preserved on validation failure.
    expect(result.current.mappings).toHaveLength(6);
    expect(result.current.dirty).toBe(true);
  });

  it('allows an empty role and updates state from the backend response', async () => {
    const backendSaved: EmployeeMapping[] = [
      { shortName: 'AnhQTV', fullName: 'Tran Quoc Anh', role: '' },
    ];
    ipcMocks.saveEmployeeMappings.mockResolvedValue(backendSaved);
    const { result } = renderHook(() => useEmployeeMappings());
    act(() => {
      result.current.setMappings([
        { shortName: '  AnhQTV ', fullName: ' Tran Quoc Anh ', role: '  ' },
      ]);
    });

    let success = false;
    await act(async () => {
      success = await result.current.saveMappings();
    });

    expect(success).toBe(true);
    expect(ipcMocks.saveEmployeeMappings).toHaveBeenCalledWith([
      { shortName: '  AnhQTV ', fullName: ' Tran Quoc Anh ', role: '  ' },
    ]);
    expect(result.current.mappings).toEqual(backendSaved);
    expect(result.current.dirty).toBe(false);
    expect(result.current.error).toBeNull();
    expect(result.current.fieldErrors).toEqual([]);
    expect(result.current.csvErrors).toEqual([]);
  });

  it('maps backend MAPPING_INVALID details to per-field errors and keeps the list', async () => {
    ipcMocks.saveEmployeeMappings.mockRejectedValue({
      code: 'MAPPING_INVALID',
      message: 'backend raw',
      details: [
        { index: 0, field: 'shortName', reason: 'Tên viết tắt bị trùng.' },
        { index: 1, field: 'fullName', reason: 'Tên thật không được để trống.' },
      ],
    });
    const { result } = renderHook(() => useEmployeeMappings());
    act(() => {
      result.current.setMappings(initialMappings);
    });

    let success = true;
    await act(async () => {
      success = await result.current.saveMappings();
    });

    expect(success).toBe(false);
    expect(result.current.error).toBe(APP_ERROR_MESSAGES.MAPPING_INVALID);
    expect(result.current.fieldErrors).toEqual([
      { index: 0, field: 'shortName', reason: 'Tên viết tắt bị trùng.' },
      { index: 1, field: 'fullName', reason: 'Tên thật không được để trống.' },
    ]);
    expect(result.current.mappings).toEqual(initialMappings);
    expect(result.current.dirty).toBe(true);
  });

  it('imports mappings from CSV, replaces the whole working list and clears dirty', async () => {
    const imported: EmployeeMapping[] = [
      { shortName: 'LanNTT', fullName: 'Nguyen Thi Lan', role: 'QA' },
    ];
    ipcMocks.importEmployeeMappingsCsv.mockResolvedValue(imported);
    const { result } = renderHook(() => useEmployeeMappings());
    act(() => {
      result.current.setMappings(initialMappings);
    });
    expect(result.current.dirty).toBe(true);

    await act(async () => {
      await result.current.importMappingsCsv('C:/import/employee_mappings.csv');
    });

    expect(ipcMocks.importEmployeeMappingsCsv).toHaveBeenCalledWith(
      'C:/import/employee_mappings.csv',
    );
    expect(result.current.mappings).toEqual(imported);
    expect(result.current.dirty).toBe(false);
    expect(result.current.error).toBeNull();
    expect(result.current.fieldErrors).toEqual([]);
    expect(result.current.csvErrors).toEqual([]);
  });

  it('keeps the working list and formats row errors when CSV import fails', async () => {
    ipcMocks.importEmployeeMappingsCsv.mockRejectedValue({
      code: 'CSV_IMPORT_INVALID',
      message: 'raw backend message',
      details: [
        {
          line: 3,
          column: 'short_name',
          field: 'shortName',
          reason: 'short_name bị trùng với dòng 2 (không phân biệt hoa thường).',
        },
        {
          line: 4,
          column: 'full_name',
          field: 'fullName',
          reason: 'Tên thật không được để trống.',
        },
      ],
    });
    const { result } = renderHook(() => useEmployeeMappings());
    act(() => {
      result.current.setMappings(initialMappings);
    });

    await act(async () => {
      await result.current.importMappingsCsv('C:/import/duplicate.csv');
    });

    expect(result.current.mappings).toEqual(initialMappings);
    expect(result.current.error).toBe(APP_ERROR_MESSAGES.CSV_IMPORT_INVALID);
    expect(result.current.csvErrors).toEqual([
      'Dòng 3, cột short_name: short_name bị trùng với dòng 2 (không phân biệt hoa thường).',
      'Dòng 4, cột full_name: Tên thật không được để trống.',
    ]);
  });

  it('exports the current working list (including unsaved edits) to CSV', async () => {
    const edited: EmployeeMapping[] = [
      { shortName: 'Edited', fullName: 'Edited User', role: 'Lead' },
    ];
    ipcMocks.exportEmployeeMappingsCsv.mockResolvedValue({
      path: 'C:/export/employee_mappings(1).csv',
      fileName: 'employee_mappings(1).csv',
    });
    const { result } = renderHook(() => useEmployeeMappings());
    act(() => {
      result.current.setMappings(edited);
    });

    await act(async () => {
      await result.current.exportMappingsCsv('C:/export/employee_mappings.csv');
    });

    expect(ipcMocks.exportEmployeeMappingsCsv).toHaveBeenCalledWith(
      'C:/export/employee_mappings.csv',
      edited,
    );
    expect(result.current.mappings).toEqual(edited);
    expect(result.current.dirty).toBe(true);
    expect(result.current.error).toBeNull();
  });

  it('maps CSV export failure without changing the list', async () => {
    ipcMocks.exportEmployeeMappingsCsv.mockRejectedValue({
      code: 'CSV_EXPORT_FAILED',
      message: 'raw',
    });
    const { result } = renderHook(() => useEmployeeMappings());
    act(() => {
      result.current.setMappings(initialMappings);
    });

    await act(async () => {
      await result.current.exportMappingsCsv('C:/readonly/employee_mappings.csv');
    });

    expect(result.current.mappings).toEqual(initialMappings);
    expect(result.current.error).toBe(APP_ERROR_MESSAGES.CSV_EXPORT_FAILED);
  });

  it('exposes client validation and detail parsing helpers', () => {
    expect(
      validateMappingsClient([
        { shortName: 'Bad/Name', fullName: 'User', role: '' },
        { shortName: "'Quoted'", fullName: 'User 2', role: '' },
        { shortName: 'A'.repeat(22), fullName: 'User 3', role: '' },
      ]).map((error) => error.index),
    ).toEqual([0, 1, 2]);

    expect(parseMappingFieldErrors('not-an-array')).toEqual([]);
    expect(parseMappingFieldErrors([{ index: '0' }])).toEqual([]);
  });
});
