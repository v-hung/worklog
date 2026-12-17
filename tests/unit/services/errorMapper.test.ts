import { describe, expect, it } from 'vitest';
import {
  APP_ERROR_MESSAGES,
  UI_MESSAGES,
} from '@/constants/ui';
import type {
  AppErrorCode,
  CsvRowError,
  WarningCode,
} from '@/models/generated/bindings';
import {
  formatCsvRowError,
  formatCsvRowErrors,
  getErrorMessage,
  mapAppError,
} from '@/services/errorMapper';

const APP_ERROR_CODES = Object.keys(APP_ERROR_MESSAGES) as AppErrorCode[];

describe('services/errorMapper', () => {
  it('maps every known AppError code to its Vietnamese message from constants', () => {
    for (const code of APP_ERROR_CODES) {
      const mapped = mapAppError({
        code,
        message: 'backend raw message',
      });
      expect(mapped.code, `code for ${code}`).toBe(code);
      expect(mapped.message, `message for ${code}`).toBe(
        APP_ERROR_MESSAGES[code],
      );
      expect(mapped.message.trim().length).toBeGreaterThan(0);
    }
  });

  it('preserves structured details for AppError mapping', () => {
    const details = {
      errors: [{ index: 1, field: 'shortName', reason: 'duplicate' }],
    };
    const mapped = mapAppError({
      code: 'MAPPING_INVALID',
      message: 'backend raw message',
      details,
    });

    expect(mapped.code).toBe('MAPPING_INVALID');
    expect(mapped.message).toBe(APP_ERROR_MESSAGES.MAPPING_INVALID);
    expect(mapped.details).toEqual(details);
  });

  it('maps CSV transfer error codes and formats CsvRowError details by line/column', () => {
    const errors: CsvRowError[] = [
      {
        line: 3,
        column: 'short_name',
        field: 'shortName',
        reason: 'short_name bị trùng với dòng 2 (không phân biệt hoa thường).',
      },
      {
        line: 5,
        reason: 'Thiếu tên thật.',
      },
    ];
    const importMapped = mapAppError({
      code: 'CSV_IMPORT_INVALID',
      message: 'backend raw message',
      details: errors,
    });
    expect(importMapped.code).toBe('CSV_IMPORT_INVALID');
    expect(importMapped.message).toBe(APP_ERROR_MESSAGES.CSV_IMPORT_INVALID);
    expect(importMapped.details).toEqual(errors);
    expect(formatCsvRowErrors(importMapped.details)).toEqual([
      'Dòng 3, cột short_name: short_name bị trùng với dòng 2 (không phân biệt hoa thường).',
      'Dòng 5: Thiếu tên thật.',
    ]);

    const exportMapped = mapAppError({
      code: 'CSV_EXPORT_FAILED',
      message: 'raw',
    });
    expect(exportMapped.code).toBe('CSV_EXPORT_FAILED');
    expect(exportMapped.message).toBe(APP_ERROR_MESSAGES.CSV_EXPORT_FAILED);
  });

  it('formats single CsvRowError entries including file-level errors', () => {
    expect(
      formatCsvRowError({
        line: 2,
        column: 'date',
        field: 'date',
        reason: 'Ngày không hợp lệ.',
      }),
    ).toBe('Dòng 2, cột date: Ngày không hợp lệ.');
    expect(
      formatCsvRowError({
        line: 4,
        column: null,
        field: null,
        reason: 'Thiếu tên ngày lễ.',
      }),
    ).toBe('Dòng 4: Thiếu tên ngày lễ.');
    expect(
      formatCsvRowError({
        line: 0,
        reason: 'Tệp không phải UTF-8 hợp lệ.',
      }),
    ).toBe('Tệp: Tệp không phải UTF-8 hợp lệ.');
    expect(formatCsvRowErrors(null)).toEqual([]);
    expect(formatCsvRowErrors([{ line: 'bad', reason: 1 }])).toEqual([]);
    expect(
      formatCsvRowErrors({
        errors: [{ line: 2, column: 'name', reason: 'Tên bị trống.' }],
      }),
    ).toEqual(['Dòng 2, cột name: Tên bị trống.']);
  });

  it('formats holiday and mapping CSV row details by line/column while preserving details', () => {
    const holidayErrors: CsvRowError[] = [
      {
        line: 2,
        column: 'date',
        field: 'date',
        reason: 'Ngày phải theo định dạng YYYY-MM-DD và tồn tại thật.',
      },
      {
        line: 5,
        column: 'name',
        field: 'name',
        reason: 'Tên ngày lễ không được để trống.',
      },
    ];
    const mapped = mapAppError({
      code: 'CSV_IMPORT_INVALID',
      message: 'raw backend',
      details: holidayErrors,
    });
    expect(mapped.code).toBe('CSV_IMPORT_INVALID');
    expect(mapped.message).toBe(APP_ERROR_MESSAGES.CSV_IMPORT_INVALID);
    expect(mapped.details).toEqual(holidayErrors);
    expect(formatCsvRowErrors(mapped.details)).toEqual([
      'Dòng 2, cột date: Ngày phải theo định dạng YYYY-MM-DD và tồn tại thật.',
      'Dòng 5, cột name: Tên ngày lễ không được để trống.',
    ]);
  });

  it('maps plain Error instances to their message', () => {
    const mapped = mapAppError(new Error('Mất kết nối IPC'));
    expect(mapped.code).toBeUndefined();
    expect(mapped.message).toBe('Mất kết nối IPC');
    expect(mapped.details).toBeUndefined();
  });

  it('maps string errors to the string value', () => {
    expect(mapAppError('Lỗi chuỗi').message).toBe('Lỗi chuỗi');
  });

  it('falls back to the shared error title for unknown error shapes', () => {
    expect(mapAppError(null).message).toBe(UI_MESSAGES.errorTitle);
    expect(mapAppError(undefined).message).toBe(UI_MESSAGES.errorTitle);
    expect(mapAppError({ foo: 'bar' }).message).toBe(UI_MESSAGES.errorTitle);
  });

  it('getErrorMessage returns the same mapped message', () => {
    const appError = {
      code: 'CSV_MISSING_COLUMNS' as const,
      message: 'raw',
    };
    expect(getErrorMessage(appError)).toBe(
      APP_ERROR_MESSAGES.CSV_MISSING_COLUMNS,
    );
    expect(getErrorMessage(new Error('Lỗi khác'))).toBe('Lỗi khác');
    expect(getErrorMessage(null)).toBe(UI_MESSAGES.errorTitle);
  });

  it('handles warnings data without confusing it with AppError codes', () => {
    const warningCode: WarningCode = 'CSV_INVALID_DATE';
    // Warning codes are not AppError codes and must not be mapped through the
    // AppError message table.
    expect(APP_ERROR_CODES).not.toContain(warningCode);
  });
});
