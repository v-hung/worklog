import {
  APP_ERROR_MESSAGES,
  CSV_ROW_ERROR_FORMATS,
  UI_MESSAGES,
} from '@/constants/ui';
import type {
  AppErrorCode,
  CsvRowError,
} from '@/models/generated/bindings';

export interface MappedAppError {
  code?: AppErrorCode;
  message: string;
  details?: unknown;
}

function isKnownAppErrorCode(value: unknown): value is AppErrorCode {
  return (
    typeof value === 'string' &&
    Object.prototype.hasOwnProperty.call(APP_ERROR_MESSAGES, value)
  );
}

function isCsvRowError(value: unknown): value is CsvRowError {
  if (typeof value !== 'object' || value === null) {
    return false;
  }
  const candidate = value as { line?: unknown; reason?: unknown };
  return typeof candidate.line === 'number' && typeof candidate.reason === 'string';
}

/**
 * Format one `CsvRowError` as "Dòng X, cột Y: reason" (or the no-column /
 * file-level variant when applicable).
 */
export function formatCsvRowError(error: CsvRowError): string {
  const reason = error.reason.trim();
  const column = typeof error.column === 'string' ? error.column.trim() : '';

  if (!Number.isFinite(error.line) || error.line <= 0) {
    return CSV_ROW_ERROR_FORMATS.fileLevel.replace('{reason}', reason);
  }

  if (column) {
    return CSV_ROW_ERROR_FORMATS.withColumn
      .replace('{line}', String(error.line))
      .replace('{column}', column)
      .replace('{reason}', reason);
  }

  return CSV_ROW_ERROR_FORMATS.withoutColumn
    .replace('{line}', String(error.line))
    .replace('{reason}', reason);
}

/**
 * Format the structured `details` of a `CSV_IMPORT_INVALID` error into a
 * display list. Accepts either a raw `CsvRowError[]` (IPC contract) or an
 * object wrapping the array in `errors`.
 */
export function formatCsvRowErrors(details: unknown): string[] {
  let rawErrors: unknown[];
  if (Array.isArray(details)) {
    rawErrors = details;
  } else if (
    typeof details === 'object' &&
    details !== null &&
    Array.isArray((details as { errors?: unknown }).errors)
  ) {
    rawErrors = (details as { errors: unknown[] }).errors;
  } else {
    rawErrors = [];
  }

  return rawErrors.filter(isCsvRowError).map(formatCsvRowError);
}

/**
 * Map lỗi `AppError` từ backend sang thông điệp hiển thị người dùng.
 */
export function mapAppError(error: unknown): MappedAppError {
  if (typeof error === 'object' && error !== null) {
    const candidate = error as {
      code?: unknown;
      message?: unknown;
      details?: unknown;
    };
    if (isKnownAppErrorCode(candidate.code)) {
      return {
        code: candidate.code,
        message: APP_ERROR_MESSAGES[candidate.code],
        details: candidate.details,
      };
    }
  }

  if (error instanceof Error) {
    return { message: error.message };
  }

  if (typeof error === 'string') {
    return { message: error };
  }

  return { message: UI_MESSAGES.errorTitle };
}

export function getErrorMessage(error: unknown): string {
  return mapAppError(error).message;
}
