import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { APP_ERROR_MESSAGES, UI_MESSAGES } from '@/constants/ui';
import type {
  AppDefaults,
  ExportResult,
  ReportCalendar,
} from '@/models/generated/bindings';

const mocks = vi.hoisted(() => ({
  ipc: {
    getAppDefaults: vi.fn(),
    previewReportCalendar: vi.fn(),
    exportExcelReport: vi.fn(),
    saveHolidayConfig: vi.fn(),
    importTimelogFiles: vi.fn(),
    removeTimelogFile: vi.fn(),
    clearTimelogFiles: vi.fn(),
    getTimelogSession: vi.fn(),
  },
  openDialog: vi.fn(),
}));

vi.mock('@/services/ipc', () => mocks.ipc);
vi.mock('@tauri-apps/plugin-dialog', () => ({ open: mocks.openDialog }));

import { ExportResultPanel } from '@/components/report/ExportResultPanel';
import ExportPage from '@/pages/ExportPage';

const defaults: AppDefaults = {
  templatePath: 'C:/templates/template.xlsx',
  defaultOutputDir: 'C:/output',
  exportDate: '2026-12-17',
  standardDailyHours: 8,
  holidays: ['2026-12-16'],
  defaultMappingsCount: 1,
};

const calendar: ReportCalendar = {
  periodStart: '2026-12-14',
  periodEnd: '2026-12-18',
  workingDays: 4,
  holidayDays: 1,
  weeks: [
    {
      index: 1,
      start: '2026-12-14',
      end: '2026-12-20',
      days: [
        {
          date: '2026-12-14',
          dayType: 'WORKDAY',
          weekdayLabel: '月',
          weekLabel: 'Week1 (月 12/14)',
          isHoliday: false,
        },
        {
          date: '2026-12-16',
          dayType: 'HOLIDAY',
          weekdayLabel: '水',
          weekLabel: 'Week1 (水 12/16)',
          isHoliday: true,
        },
      ],
    },
  ],
};

const exportResult: ExportResult = {
  outputPath: 'C:/output/実績稼働時間管理表_製造第二課-20261217(1).xlsx',
  fileName: '実績稼働時間管理表_製造第二課-20261217(1).xlsx',
  sheetNames: ['実績稼働時間', '集計_Dashboard', 'TimeSheet_HungNV'],
  employeesExported: 1,
  recalculatedCells: 12,
  warnings: [
    {
      fileName: 'Trần Văn B',
      line: 0,
      field: 'fullName',
      code: 'UNMAPPED_EMPLOYEE',
      message: 'Nhân sự chưa có trong danh sách ánh xạ; đã dùng tên tạm.',
    },
  ],
};

describe('report page components', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    mocks.openDialog.mockResolvedValue(null);
    mocks.ipc.getAppDefaults.mockResolvedValue(defaults);
    mocks.ipc.previewReportCalendar.mockResolvedValue(calendar);
    mocks.ipc.exportExcelReport.mockResolvedValue(exportResult);
    mocks.ipc.saveHolidayConfig.mockResolvedValue({
      holidays: ['2026-12-16'],
    });
  });

  it('loads defaults, updates period on month change and allows overrides', async () => {
    render(<ExportPage />);

    expect(await screen.findByLabelText(UI_MESSAGES.reportYearLabel)).toHaveValue(
      2026,
    );
    expect(screen.getByLabelText(UI_MESSAGES.reportMonthLabel)).toHaveValue(12);
    expect(screen.getByLabelText(UI_MESSAGES.reportPeriodStartLabel)).toHaveValue(
      '2026-12-01',
    );
    expect(screen.getByLabelText(UI_MESSAGES.reportPeriodEndLabel)).toHaveValue(
      '2026-12-31',
    );

    const monthInput = screen.getByLabelText(UI_MESSAGES.reportMonthLabel);
    await userEvent.clear(monthInput);
    await userEvent.type(monthInput, '2');
    expect(screen.getByLabelText(UI_MESSAGES.reportPeriodEndLabel)).toHaveValue(
      '2026-02-28',
    );
    expect(screen.getByLabelText(UI_MESSAGES.reportStandardDaysLabel)).toHaveValue(
      28,
    );

    const startInput = screen.getByLabelText(UI_MESSAGES.reportPeriodStartLabel);
    await userEvent.clear(startInput);
    await userEvent.type(startInput, '2026-02-05');
    const endInput = screen.getByLabelText(UI_MESSAGES.reportPeriodEndLabel);
    await userEvent.clear(endInput);
    await userEvent.type(endInput, '2026-02-10');
    const daysInput = screen.getByLabelText(UI_MESSAGES.reportStandardDaysLabel);
    await userEvent.clear(daysInput);
    await userEvent.type(daysInput, '6');
    const hoursInput = screen.getByLabelText(
      UI_MESSAGES.reportStandardDailyHoursLabel,
    );
    await userEvent.clear(hoursInput);
    await userEvent.type(hoursInput, '7.5');

    expect(startInput).toHaveValue('2026-02-05');
    expect(endInput).toHaveValue('2026-02-10');
    expect(daysInput).toHaveValue(6);
    expect(hoursInput).toHaveValue(7.5);
  });

  it('adds and removes holidays and saves them', async () => {
    render(<ExportPage />);
    await screen.findByText('2026-12-16');

    const holidayInput = screen.getByLabelText(UI_MESSAGES.holidayDateLabel);
    await userEvent.clear(holidayInput);
    await userEvent.type(holidayInput, '2026-12-15');
    await userEvent.click(
      screen.getByRole('button', { name: UI_MESSAGES.addHoliday }),
    );
    expect(await screen.findByText('2026-12-15')).toBeInTheDocument();

    await userEvent.click(
      screen.getByRole('button', {
        name: `${UI_MESSAGES.removeHoliday} 2026-12-16`,
      }),
    );
    expect(screen.queryByText('2026-12-16')).not.toBeInTheDocument();

    await userEvent.click(
      screen.getByRole('button', { name: UI_MESSAGES.saveHolidays }),
    );
    await waitFor(() => {
      expect(mocks.ipc.saveHolidayConfig).toHaveBeenCalledWith({
        holidays: ['2026-12-15'],
      });
    });
  });

  it('previews the calendar and displays weeks/holiday badges', async () => {
    render(<ExportPage />);
    await screen.findByLabelText(UI_MESSAGES.reportYearLabel);
    await userEvent.click(
      screen.getByRole('button', { name: UI_MESSAGES.previewCalendar }),
    );

    await waitFor(() => {
      expect(mocks.ipc.previewReportCalendar).toHaveBeenCalledTimes(1);
    });
    expect(await screen.findByText('Week1 (月 12/14)')).toBeInTheDocument();
    expect(screen.getByText('Week1 (水 12/16)')).toBeInTheDocument();
    expect(
      screen.getByText(
        `${UI_MESSAGES.calendarWorkingDaysLabel}: 4`,
      ),
    ).toBeInTheDocument();
    expect(
      screen.getByText(`${UI_MESSAGES.calendarHolidayDaysLabel}: 1`),
    ).toBeInTheDocument();
  });

  it('exports the report and displays fileName, sheets, counts and warnings', async () => {
    mocks.openDialog.mockResolvedValueOnce('D:/exports');
    render(<ExportPage />);
    await screen.findByLabelText(UI_MESSAGES.reportYearLabel);

    await userEvent.click(
      screen.getByRole('button', { name: UI_MESSAGES.chooseOutputDir }),
    );
    await waitFor(() => {
      expect(mocks.openDialog).toHaveBeenCalledWith(
        expect.objectContaining({ directory: true, multiple: false }),
      );
    });
    expect(screen.getByLabelText(UI_MESSAGES.reportOutputDirLabel)).toHaveValue(
      'D:/exports',
    );

    await userEvent.click(
      screen.getByRole('button', { name: UI_MESSAGES.exportReport }),
    );

    expect(
      await screen.findByText(exportResult.fileName),
    ).toBeInTheDocument();
    expect(screen.getByText(exportResult.outputPath)).toBeInTheDocument();
    expect(screen.getByText('実績稼働時間')).toBeInTheDocument();
    expect(screen.getByText('集計_Dashboard')).toBeInTheDocument();
    expect(screen.getByText('TimeSheet_HungNV')).toBeInTheDocument();
    expect(screen.getByText('UNMAPPED_EMPLOYEE')).toBeInTheDocument();
    expect(
      screen.getByText(
        'Nhân sự chưa có trong danh sách ánh xạ; đã dùng tên tạm.',
      ),
    ).toBeInTheDocument();
    expect(mocks.ipc.exportExcelReport).toHaveBeenCalledWith(
      expect.objectContaining({ outputDir: 'D:/exports' }),
    );
  });

  it('shows UNMAPPED_EMPLOYEE and SHORT_NAME_COLLISION warnings in the result panel', () => {
    render(
      <ExportResultPanel
        result={{
          ...exportResult,
          warnings: [
            {
              fileName: 'Trần Văn B',
              line: 0,
              field: 'fullName',
              code: 'UNMAPPED_EMPLOYEE',
              message: '',
            },
            {
              fileName: 'Nguyễn Văn C',
              line: 0,
              field: 'shortName',
              code: 'SHORT_NAME_COLLISION',
              message: 'Tên viết tắt bị trùng; đã dùng tên tạm kèm hậu tố.',
            },
          ],
        }}
      />,
    );

    expect(screen.getByText('UNMAPPED_EMPLOYEE')).toBeInTheDocument();
    expect(
      screen.getByText(
        'Nhân sự chưa có trong danh sách ánh xạ; đã dùng tên tạm.',
      ),
    ).toBeInTheDocument();
    expect(screen.getByText('SHORT_NAME_COLLISION')).toBeInTheDocument();
    expect(
      screen.getByText('Tên viết tắt bị trùng; đã dùng tên tạm kèm hậu tố.'),
    ).toBeInTheDocument();
  });

  it('shows mapped export errors and keeps the current config state', async () => {
    mocks.ipc.exportExcelReport.mockRejectedValue({
      code: 'TEMPLATE_NOT_FOUND',
      message: 'raw backend message',
    });
    render(<ExportPage />);
    const startInput = await screen.findByLabelText(
      UI_MESSAGES.reportPeriodStartLabel,
    );
    await userEvent.clear(startInput);
    await userEvent.type(startInput, '2026-12-14');

    await userEvent.click(
      screen.getByRole('button', { name: UI_MESSAGES.exportReport }),
    );

    expect(
      await screen.findByText(APP_ERROR_MESSAGES.TEMPLATE_NOT_FOUND),
    ).toBeInTheDocument();
    expect(
      screen.getByLabelText(UI_MESSAGES.reportPeriodStartLabel),
    ).toHaveValue('2026-12-14');
    expect(
      screen.getByLabelText(UI_MESSAGES.reportOutputDirLabel),
    ).toHaveValue('C:/output');
  });
});
