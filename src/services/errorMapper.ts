import { APP_ERROR_MESSAGES, UI_MESSAGES } from '@/constants/ui';
import type { AppErrorCode } from '@/models/generated/bindings';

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
