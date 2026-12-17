import { act, renderHook } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { APP_ERROR_MESSAGES } from '@/constants/ui';
import type { EmployeeMapping } from '@/models/generated/bindings';

const ipcMocks = vi.hoisted(() => ({
  listEmployeeMappings: vi.fn(),
  saveEmployeeMappings: vi.fn(),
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
  });

  it('validates empty and duplicate short names before calling save', async () => {
    const { result } = renderHook(() => useEmployeeMappings());
    act(() => {
      result.current.setMappings([
        { shortName: '  ', fullName: 'User 1', role: '' },
        { shortName: 'Dup', fullName: 'User 2', role: '' },
        { shortName: 'dup', fullName: '', role: '' },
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
  });

  it('maps backend MAPPING_INVALID details to field errors', async () => {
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
  });

  it('supports add, update and remove operations and marks dirty', () => {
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
    expect(result.current.mappings[0].shortName).toBe('B');

    act(() => {
      result.current.removeMapping(0);
    });
    expect(result.current.mappings).toEqual([]);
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
