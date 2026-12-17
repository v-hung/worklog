import { act, renderHook } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { APP_ERROR_MESSAGES } from '@/constants/ui';
import type { Holiday } from '@/models/generated/bindings';

const ipcMocks = vi.hoisted(() => ({
  listHolidays: vi.fn(),
  saveHolidays: vi.fn(),
  importHolidaysCsv: vi.fn(),
  exportHolidaysCsv: vi.fn(),
}));

vi.mock('@/services/ipc', () => ipcMocks);

import { useHolidays } from '@/hooks/useHolidays';

type HolidayConfigV2 = {
  version: 2;
  holidays: Holiday[];
};

const initialHolidays: Holiday[] = [
  { date: '2026-11-03', name: '文化の日' },
  { date: '2026-11-23', name: '勤労感謝の日' },
];

function config(holidays: Holiday[]): HolidayConfigV2 {
  return { version: 2, holidays };
}

describe('hooks/useHolidays', () => {
  beforeEach(() => {
    ipcMocks.listHolidays.mockReset();
    ipcMocks.saveHolidays.mockReset();
    ipcMocks.importHolidaysCsv.mockReset();
    ipcMocks.exportHolidaysCsv.mockReset();
  });

  it('loads the normalized v2 config including legacy dates with the default name', async () => {
    const normalized = config([
      { date: '2026-11-03', name: 'Ngày lễ' },
      { date: '2026-11-23', name: '勤労感謝の日' },
    ]);
    ipcMocks.listHolidays.mockResolvedValue(normalized);
    const { result } = renderHook(() => useHolidays());

    await act(async () => {
      await result.current.loadHolidays();
    });

    expect(ipcMocks.listHolidays).toHaveBeenCalledTimes(1);
    expect(result.current.holidays).toEqual(normalized.holidays);
    expect(result.current.loading).toBe(false);
    expect(result.current.error).toBeNull();
    expect(result.current.dirty).toBe(false);
    expect(result.current.fieldErrors).toEqual([]);
    expect(result.current.csvErrors).toEqual([]);
  });

  it('supports inline add, update and remove operations and marks dirty', () => {
    const { result } = renderHook(() => useHolidays());

    act(() => {
      result.current.addHoliday({ date: '2026-11-03', name: '文化の日' });
    });
    expect(result.current.holidays).toEqual([
      { date: '2026-11-03', name: '文化の日' },
    ]);
    expect(result.current.dirty).toBe(true);

    act(() => {
      result.current.updateHoliday(0, {
        date: '2026-11-04',
        name: 'Ngày lễ mới',
      });
    });
    expect(result.current.holidays[0]).toEqual({
      date: '2026-11-04',
      name: 'Ngày lễ mới',
    });
    expect(result.current.dirty).toBe(true);

    act(() => {
      result.current.removeHoliday(0);
    });
    expect(result.current.holidays).toEqual([]);
    expect(result.current.dirty).toBe(true);
  });

  it('validates strict date, name and duplicate dates before calling save', async () => {
    const { result } = renderHook(() => useHolidays());
    act(() => {
      result.current.setHolidays([
        { date: '2026-02-30', name: 'Ngày không tồn tại' },
        { date: '2026/11/03', name: 'Sai định dạng' },
        { date: '2026-11-03', name: '   ' },
        { date: '2026-11-04', name: 'Lễ hợp lệ' },
        { date: '2026-11-04', name: 'Trùng ngày' },
      ]);
    });
    expect(result.current.dirty).toBe(true);

    let success = true;
    await act(async () => {
      success = await result.current.saveHolidays();
    });

    expect(success).toBe(false);
    expect(ipcMocks.saveHolidays).not.toHaveBeenCalled();
    expect(result.current.error).toBe(APP_ERROR_MESSAGES.HOLIDAY_CONFIG_INVALID);
    const fields = result.current.fieldErrors.map((error) => ({
      index: error.index,
      field: error.field,
    }));
    expect(fields).toContainEqual({ index: 0, field: 'date' });
    expect(fields).toContainEqual({ index: 1, field: 'date' });
    expect(fields).toContainEqual({ index: 2, field: 'name' });
    expect(fields).toContainEqual({ index: 4, field: 'date' });
    expect(
      result.current.fieldErrors.every((error) => error.reason.trim().length > 0),
    ).toBe(true);
    expect(result.current.holidays).toHaveLength(5);
    expect(result.current.dirty).toBe(true);
  });

  it('saves through saveHolidays, normalizes to backend response and clears dirty', async () => {
    const backendSaved = config([
      { date: '2026-11-03', name: '文化の日' },
      { date: '2026-11-23', name: '勤労感謝の日' },
    ]);
    ipcMocks.saveHolidays.mockResolvedValue(backendSaved);
    const { result } = renderHook(() => useHolidays());
    act(() => {
      result.current.setHolidays([
        { date: '2026-11-23', name: ' 勤労感謝の日 ' },
        { date: '2026-11-03', name: ' 文化の日 ' },
      ]);
    });

    let success = false;
    await act(async () => {
      success = await result.current.saveHolidays();
    });

    expect(success).toBe(true);
    expect(ipcMocks.saveHolidays).toHaveBeenCalledWith(
      config([
        { date: '2026-11-23', name: ' 勤労感謝の日 ' },
        { date: '2026-11-03', name: ' 文化の日 ' },
      ]),
    );
    expect(result.current.holidays).toEqual(backendSaved.holidays);
    expect(result.current.dirty).toBe(false);
    expect(result.current.error).toBeNull();
    expect(result.current.fieldErrors).toEqual([]);
  });

  it('maps backend HOLIDAY_CONFIG_INVALID details per field and keeps the list', async () => {
    ipcMocks.saveHolidays.mockRejectedValue({
      code: 'HOLIDAY_CONFIG_INVALID',
      message: 'backend raw',
      details: [
        { index: 0, field: 'date', reason: 'Ngày lễ bị trùng.' },
      ],
    });
    const { result } = renderHook(() => useHolidays());
    act(() => {
      result.current.setHolidays(initialHolidays);
    });

    let success = true;
    await act(async () => {
      success = await result.current.saveHolidays();
    });

    expect(success).toBe(false);
    expect(result.current.error).toBe(
      APP_ERROR_MESSAGES.HOLIDAY_CONFIG_INVALID,
    );
    expect(result.current.fieldErrors).toEqual([
      { index: 0, field: 'date', reason: 'Ngày lễ bị trùng.' },
    ]);
    expect(result.current.holidays).toEqual(initialHolidays);
    expect(result.current.dirty).toBe(true);
  });

  it('imports holidays from CSV, replaces the whole list and clears dirty', async () => {
    const imported = config([
      { date: '2026-12-16', name: 'Lễ nhập' },
    ]);
    ipcMocks.importHolidaysCsv.mockResolvedValue(imported);
    const { result } = renderHook(() => useHolidays());
    act(() => {
      result.current.setHolidays(initialHolidays);
    });

    await act(async () => {
      await result.current.importHolidaysCsv('C:/import/holidays.csv');
    });

    expect(ipcMocks.importHolidaysCsv).toHaveBeenCalledWith(
      'C:/import/holidays.csv',
    );
    expect(result.current.holidays).toEqual(imported.holidays);
    expect(result.current.dirty).toBe(false);
    expect(result.current.error).toBeNull();
    expect(result.current.fieldErrors).toEqual([]);
    expect(result.current.csvErrors).toEqual([]);
  });

  it('keeps the existing list and formats row errors when CSV import fails', async () => {
    ipcMocks.importHolidaysCsv.mockRejectedValue({
      code: 'CSV_IMPORT_INVALID',
      message: 'raw backend message',
      details: [
        {
          line: 2,
          column: 'date',
          field: 'date',
          reason: 'Ngày không hợp lệ (YYYY-MM-DD).',
        },
        { line: 5, reason: 'Tệp có lỗi chung.' },
      ],
    });
    const { result } = renderHook(() => useHolidays());
    act(() => {
      result.current.setHolidays(initialHolidays);
    });

    await act(async () => {
      await result.current.importHolidaysCsv('C:/import/invalid.csv');
    });

    expect(result.current.holidays).toEqual(initialHolidays);
    expect(result.current.error).toBe(APP_ERROR_MESSAGES.CSV_IMPORT_INVALID);
    expect(result.current.csvErrors).toEqual([
      'Dòng 2, cột date: Ngày không hợp lệ (YYYY-MM-DD).',
      'Dòng 5: Tệp có lỗi chung.',
    ]);
  });

  it('exports the current working list and maps CSV export failures', async () => {
    ipcMocks.exportHolidaysCsv.mockResolvedValueOnce({
      path: 'C:/export/holidays(1).csv',
      fileName: 'holidays(1).csv',
    });
    const { result } = renderHook(() => useHolidays());
    act(() => {
      result.current.setHolidays(initialHolidays);
    });

    await act(async () => {
      await result.current.exportHolidaysCsv('C:/export/holidays.csv');
    });

    expect(ipcMocks.exportHolidaysCsv).toHaveBeenCalledWith(
      'C:/export/holidays.csv',
      initialHolidays,
    );
    expect(result.current.holidays).toEqual(initialHolidays);
    expect(result.current.dirty).toBe(true);
    expect(result.current.error).toBeNull();

    ipcMocks.exportHolidaysCsv.mockRejectedValueOnce({
      code: 'CSV_EXPORT_FAILED',
      message: 'raw',
    });
    await act(async () => {
      await result.current.exportHolidaysCsv('C:/readonly/holidays.csv');
    });
    expect(result.current.error).toBe(APP_ERROR_MESSAGES.CSV_EXPORT_FAILED);
    expect(result.current.holidays).toEqual(initialHolidays);
  });
});
