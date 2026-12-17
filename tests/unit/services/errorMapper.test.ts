import { describe, expect, it } from 'vitest';
import {
  APP_ERROR_MESSAGES,
  UI_MESSAGES,
} from '@/constants/ui';
import type {
  AppErrorCode,
  WarningCode,
} from '@/models/generated/bindings';
import { getErrorMessage, mapAppError } from '@/services/errorMapper';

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
