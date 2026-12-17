import { readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import {
  APP_ERROR_MESSAGES,
  APP_TITLE,
  FILE_STATUS_LABELS,
  UI_MESSAGES,
  WARNING_MESSAGES,
} from '@/constants/ui';
import {
  APP_ROUTES,
  DEFAULT_ROUTE,
  DEFAULT_ROUTE_PATH,
  getRouteLabel,
  getRoutePath,
  isUiTabId,
} from '@/constants/routes';

const EXPECTED_APP_ERROR_CODES = [
  'CSV_READ_FAILED',
  'CSV_MISSING_COLUMNS',
  'MAPPING_INVALID',
  'CONFIG_IO_ERROR',
  'HOLIDAY_CONFIG_INVALID',
  'INVALID_REPORT_CONFIG',
  'TEMPLATE_NOT_FOUND',
  'TEMPLATE_INVALID',
  'NO_EMPLOYEES_IN_PERIOD',
  'OUTPUT_DIR_NOT_WRITABLE',
  'OUTPUT_WRITE_FAILED',
  'FORMULA_UNSUPPORTED',
  'RECALCULATION_FAILED',
  'SHEET_NAME_INVALID',
  'FILE_NOT_FOUND',
  'INTERNAL_ERROR',
] as const;

const EXPECTED_WARNING_CODES = [
  'CSV_READ_ERROR',
  'CSV_MISSING_COLUMNS',
  'CSV_INVALID_ENCODING',
  'CSV_INVALID_DATE',
  'CSV_INVALID_HOURS',
  'CSV_UNKNOWN_ISSUE_CATEGORY',
  'CSV_MISSING_TASK_CODE',
  'CSV_EMPTY_USER',
  'UNMAPPED_EMPLOYEE',
  'SHORT_NAME_COLLISION',
] as const;

const EXPECTED_FILE_STATUSES = ['OK', 'WITH_WARNINGS', 'FAILED'] as const;

const CONSTANTS_DIR = path.resolve(process.cwd(), 'src', 'constants');
const BINDINGS_PATH = path.resolve(
  process.cwd(),
  'src',
  'models',
  'generated',
  'bindings.ts',
);

function parseBindingsUnion(typeName: string): string[] {
  const source = readFileSync(BINDINGS_PATH, 'utf8');
  const match = new RegExp(
    `export type ${typeName} = ([^;]+);`,
  ).exec(source);
  if (!match) {
    throw new Error(`Cannot find exported union type ${typeName} in bindings`);
  }
  return Array.from(match[1].matchAll(/"([^"]+)"/g), (item) => item[1]);
}

function collectTypeScriptFiles(directory: string): string[] {
  return readdirSync(directory, { withFileTypes: true }).flatMap((entry) => {
    const fullPath = path.join(directory, entry.name);
    if (entry.isDirectory()) {
      return collectTypeScriptFiles(fullPath);
    }
    return entry.isFile() && entry.name.endsWith('.ts') ? [fullPath] : [];
  });
}

describe('frontend constants/ui', () => {
  it('provides a non-empty Vietnamese message for every AppErrorCode', () => {
    expect(Object.keys(APP_ERROR_MESSAGES).sort()).toEqual(
      [...EXPECTED_APP_ERROR_CODES].sort(),
    );
    for (const code of EXPECTED_APP_ERROR_CODES) {
      const message = APP_ERROR_MESSAGES[code];
      expect(typeof message, `missing message for ${code}`).toBe('string');
      expect(message.trim().length, `empty message for ${code}`).toBeGreaterThan(
        0,
      );
    }
  });

  it('provides a non-empty Vietnamese message for every WarningCode', () => {
    expect(Object.keys(WARNING_MESSAGES).sort()).toEqual(
      [...EXPECTED_WARNING_CODES].sort(),
    );
    for (const code of EXPECTED_WARNING_CODES) {
      const message = WARNING_MESSAGES[code];
      expect(typeof message, `missing message for ${code}`).toBe('string');
      expect(message.trim().length, `empty message for ${code}`).toBeGreaterThan(
        0,
      );
    }
  });

  it('covers every AppErrorCode, WarningCode and FileStatus generated from Rust bindings', () => {
    expect(parseBindingsUnion('AppErrorCode').sort()).toEqual(
      Object.keys(APP_ERROR_MESSAGES).sort(),
    );
    expect(parseBindingsUnion('WarningCode').sort()).toEqual(
      Object.keys(WARNING_MESSAGES).sort(),
    );
    expect(parseBindingsUnion('FileStatus').sort()).toEqual(
      Object.keys(FILE_STATUS_LABELS).sort(),
    );
    for (const code of parseBindingsUnion('AppErrorCode')) {
      expect(APP_ERROR_MESSAGES[code as keyof typeof APP_ERROR_MESSAGES].trim())
        .not.toBe('');
    }
    for (const code of parseBindingsUnion('WarningCode')) {
      expect(WARNING_MESSAGES[code as keyof typeof WARNING_MESSAGES].trim())
        .not.toBe('');
    }
  });

  it('provides labels for every FileStatus and non-empty shared UI text', () => {
    expect(Object.keys(FILE_STATUS_LABELS).sort()).toEqual(
      [...EXPECTED_FILE_STATUSES].sort(),
    );
    for (const status of EXPECTED_FILE_STATUSES) {
      expect(FILE_STATUS_LABELS[status].trim().length).toBeGreaterThan(0);
    }
    expect(APP_TITLE.trim().length).toBeGreaterThan(0);
    expect(UI_MESSAGES.fieldErrorsTitle.trim().length).toBeGreaterThan(0);
    expect(UI_MESSAGES.saveMappings.trim().length).toBeGreaterThan(0);
    for (const [key, value] of Object.entries(UI_MESSAGES)) {
      expect(value.trim().length, `empty UI message for ${key}`).toBeGreaterThan(
        0,
      );
    }
  });
});

describe('frontend constants/routes', () => {
  it('defines the three valid, unique UI tabs with matching labels', () => {
    expect(APP_ROUTES.map((route) => route.id)).toEqual([
      'timelog',
      'employees',
      'export',
    ]);
    expect(new Set(APP_ROUTES.map((route) => route.id)).size).toBe(
      APP_ROUTES.length,
    );

    for (const route of APP_ROUTES) {
      expect(route.label.trim().length).toBeGreaterThan(0);
      expect(isUiTabId(route.id)).toBe(true);
      expect(getRouteLabel(route.id)).toBe(route.label);
    }

    expect(APP_ROUTES.some((route) => route.id === DEFAULT_ROUTE)).toBe(true);
    expect(isUiTabId(DEFAULT_ROUTE)).toBe(true);
    expect(isUiTabId('')).toBe(false);
    expect(isUiTabId('unknown')).toBe(false);
    expect(isUiTabId('timelog ')).toBe(false);
  });

  it('defines unique hash route paths and helpers for every route', () => {
    expect(APP_ROUTES.map((route) => route.id)).toEqual([
      'timelog',
      'employees',
      'export',
    ]);
    expect(APP_ROUTES.map((route) => route.path)).toEqual([
      '/timelog',
      '/employees',
      '/export',
    ]);
    expect(new Set(APP_ROUTES.map((route) => route.path)).size).toBe(
      APP_ROUTES.length,
    );
    for (const route of APP_ROUTES) {
      expect(route.path.startsWith('/')).toBe(true);
      expect(getRoutePath(route.id)).toBe(route.path);
    }
    expect(DEFAULT_ROUTE_PATH).toBe('/timelog');
    expect(DEFAULT_ROUTE).toBe('timelog');
  });
});

describe('frontend constants guard', () => {
  it('contains no business sheet names or Excel coordinates in src/constants', () => {
    const sourceFiles = collectTypeScriptFiles(CONSTANTS_DIR);
    expect(sourceFiles.length).toBeGreaterThan(0);

    const forbiddenSheetFragments = [
      '実績稼働時間',
      '集計_Dashboard',
      'TimeSheet_',
    ] as const;
    const excelCoordinatePattern =
      /(?:^|[^A-Za-z0-9_$])\$?[A-Z]{1,3}\$?[1-9]\d*(?::\$?[A-Z]{1,3}\$?[1-9]\d*)?(?=$|[^A-Za-z0-9_])/;

    for (const filePath of sourceFiles) {
      const relativePath = path.relative(CONSTANTS_DIR, filePath);
      const content = readFileSync(filePath, 'utf8');

      for (const fragment of forbiddenSheetFragments) {
        expect(
          content.includes(fragment),
          `${relativePath} must not contain business sheet name: ${fragment}`,
        ).toBe(false);
      }
      expect(
        excelCoordinatePattern.test(content),
        `${relativePath} must not contain Excel cell/range coordinates`,
      ).toBe(false);
    }
  });
});
