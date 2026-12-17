import {
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { UI_MESSAGES } from '@/constants/ui';
import { SETTINGS_MESSAGES } from '@/constants/settings';
import type { Holiday } from '@/models/generated/bindings';

const mocks = vi.hoisted(() => ({
  ipc: {
    importTimelogFiles: vi.fn(),
    removeTimelogFile: vi.fn(),
    clearTimelogFiles: vi.fn(),
    getTimelogSession: vi.fn(),
    listEmployeeMappings: vi.fn(),
    saveEmployeeMappings: vi.fn(),
    importEmployeeMappingsCsv: vi.fn(),
    exportEmployeeMappingsCsv: vi.fn(),
    getAppDefaults: vi.fn(),
    getHolidayConfig: vi.fn(),
    saveHolidayConfig: vi.fn(),
    listHolidays: vi.fn(),
    saveHolidays: vi.fn(),
    addHoliday: vi.fn(),
    updateHoliday: vi.fn(),
    deleteHoliday: vi.fn(),
    importHolidaysCsv: vi.fn(),
    exportHolidaysCsv: vi.fn(),
    previewReportCalendar: vi.fn(),
    exportExcelReport: vi.fn(),
  },
  openDialog: vi.fn(),
  saveDialog: vi.fn(),
  listen: vi.fn(),
}));

vi.mock('@/services/ipc', () => mocks.ipc);
vi.mock('@tauri-apps/plugin-dialog', () => ({
  open: mocks.openDialog,
  save: mocks.saveDialog,
}));
vi.mock('@tauri-apps/api/event', () => ({
  listen: mocks.listen,
}));

import App from '@/App';

const emptyView = { files: [], warnings: [], summaries: [] };

function config(holidays: Holiday[]) {
  return { version: 2 as const, holidays };
}

function dateInputs(): HTMLElement[] {
  return screen.getAllByLabelText(
    new RegExp(SETTINGS_MESSAGES.holidayDateLabel),
  );
}

function nameInputs(): HTMLElement[] {
  return screen.getAllByLabelText(
    new RegExp(SETTINGS_MESSAGES.holidayNameLabel),
  );
}

async function addHolidayRow(expectedCount: number): Promise<void> {
  const buttons = screen.getAllByRole('button', {
    name: SETTINGS_MESSAGES.addHolidayRow,
  });
  await userEvent.click(buttons[0]);
  await waitFor(() => expect(dateInputs()).toHaveLength(expectedCount));
}

async function confirmDialogWithMatchingLabel() {
  const dialog = await screen.findByRole('dialog');
  const confirmButton = within(dialog)
    .getAllByRole('button')
    .find(
      (button) =>
        /xóa|xác nhận|đồng ý/i.test(button.textContent ?? '') &&
        button.textContent !== UI_MESSAGES.cancel,
    );
  if (!confirmButton) {
    throw new Error('Confirm button not found in dialog');
  }
  await userEvent.click(confirmButton);
}

describe('Settings holidays flow integration', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.history.replaceState(null, '', '/#/settings/holidays');
    mocks.openDialog.mockResolvedValue(null);
    mocks.saveDialog.mockResolvedValue(null);
    mocks.listen.mockResolvedValue(() => {});
    mocks.ipc.getTimelogSession.mockResolvedValue(emptyView);
    mocks.ipc.importTimelogFiles.mockResolvedValue(emptyView);
    mocks.ipc.removeTimelogFile.mockResolvedValue(emptyView);
    mocks.ipc.clearTimelogFiles.mockResolvedValue(emptyView);
    mocks.ipc.listEmployeeMappings.mockResolvedValue([]);
    mocks.ipc.listHolidays.mockResolvedValue(config([]));
  });

  it('loads normalized legacy holidays and performs inline add/edit/delete with Save persistence', async () => {
    mocks.ipc.listHolidays.mockResolvedValue(
      config([{ date: '2026-11-03', name: 'Ngày lễ' }]),
    );
    const expectedSaved = config([
      { date: '2026-12-16', name: 'Thành lập mới' },
    ]);
    mocks.ipc.saveHolidays.mockResolvedValue(expectedSaved);

    render(<App />);
    expect(
      await screen.findByRole('heading', { name: SETTINGS_MESSAGES.pageTitle }),
    ).toBeInTheDocument();
    expect(await screen.findByDisplayValue('2026-11-03')).toBeInTheDocument();
    expect(screen.getByDisplayValue('Ngày lễ')).toBeInTheDocument();

    // Edit the existing row inline.
    const existingName = screen.getByDisplayValue('Ngày lễ');
    await userEvent.clear(existingName);
    await userEvent.type(existingName, '文化の日');

    // Add another holiday row inline.
    await addHolidayRow(2);
    fireEvent.change(dateInputs()[1], { target: { value: '2026-12-16' } });
    await waitFor(() =>
      expect(screen.getAllByDisplayValue('2026-12-16')).toHaveLength(1),
    );
    await userEvent.type(nameInputs()[1], 'Thành lập');
    await waitFor(() =>
      expect(screen.getByDisplayValue('Thành lập')).toBeInTheDocument(),
    );
    const nameToEdit = screen.getByDisplayValue('Thành lập');
    await userEvent.clear(nameToEdit);
    await userEvent.type(nameToEdit, 'Thành lập mới');

    // Delete the original row after confirmation.
    await userEvent.click(
      screen.getByRole('button', { name: /Xóa.*2026-11-03/ }),
    );
    expect(await screen.findByRole('dialog')).toBeInTheDocument();
    await confirmDialogWithMatchingLabel();
    await waitFor(() => expect(dateInputs()).toHaveLength(1));
    expect(screen.queryByDisplayValue('2026-11-03')).not.toBeInTheDocument();

    await userEvent.click(
      screen.getByRole('button', { name: UI_MESSAGES.saveHolidays }),
    );
    await waitFor(() => {
      expect(mocks.ipc.saveHolidays).toHaveBeenCalledWith(expectedSaved);
    });
    expect(await screen.findByDisplayValue('Thành lập mới')).toBeInTheDocument();
  });

  it('validates strict date, required name and duplicate date inline without calling save', async () => {
    render(<App />);
    await screen.findByText(SETTINGS_MESSAGES.holidaysEmptyTitle);

    await addHolidayRow(1);
    fireEvent.change(dateInputs()[0], { target: { value: '2026-02-30' } });
    await userEvent.type(nameInputs()[0], 'Sai ngày');

    await addHolidayRow(2);
    fireEvent.change(dateInputs()[1], { target: { value: '2026-11-03' } });
    // Leave the second row's name empty.

    await addHolidayRow(3);
    fireEvent.change(dateInputs()[2], { target: { value: '2026-11-04' } });
    await userEvent.type(nameInputs()[2], 'Hợp lệ');

    await addHolidayRow(4);
    fireEvent.change(dateInputs()[3], { target: { value: '2026-11-04' } });
    await userEvent.type(nameInputs()[3], 'Trùng ngày');

    await userEvent.click(
      screen.getByRole('button', { name: UI_MESSAGES.saveHolidays }),
    );

    await waitFor(() => expect(mocks.ipc.saveHolidays).not.toHaveBeenCalled());
    expect(dateInputs()[0]).toHaveAttribute('aria-invalid', 'true');
    expect(dateInputs()[3]).toHaveAttribute('aria-invalid', 'true');
    expect(nameInputs()[1]).toHaveAttribute('aria-invalid', 'true');
    expect(screen.getAllByRole('alert').length).toBeGreaterThan(0);
    expect(screen.getByDisplayValue('Sai ngày')).toBeInTheDocument();
  });

  it('exports and imports CSV using dialogs and replaces the list on valid import', async () => {
    const initial = config([
      { date: '2026-11-03', name: '文化の日' },
      { date: '2026-11-23', name: '勤労感謝の日' },
    ]);
    mocks.ipc.listHolidays.mockResolvedValue(initial);
    mocks.saveDialog.mockResolvedValue('C:/out/holidays.csv');
    mocks.ipc.exportHolidaysCsv.mockResolvedValue({
      path: 'C:/out/holidays(1).csv',
      fileName: 'holidays(1).csv',
    });
    mocks.openDialog.mockResolvedValue('C:/in/holidays.csv');
    const imported = config([
      { date: '2026-12-16', name: 'Lễ nhập' },
    ]);
    mocks.ipc.importHolidaysCsv.mockResolvedValue(imported);

    render(<App />);
    expect(await screen.findByDisplayValue('文化の日')).toBeInTheDocument();

    await userEvent.click(
      screen.getByRole('button', { name: SETTINGS_MESSAGES.exportCsv }),
    );
    await waitFor(() => expect(mocks.saveDialog).toHaveBeenCalledTimes(1));
    await waitFor(() =>
      expect(mocks.ipc.exportHolidaysCsv).toHaveBeenCalledWith(
        'C:/out/holidays.csv',
        initial.holidays,
      ),
    );
    expect(await screen.findByText(/holidays\(1\)\.csv/)).toBeInTheDocument();

    await userEvent.click(
      screen.getByRole('button', { name: SETTINGS_MESSAGES.importCsv }),
    );
    await waitFor(() => expect(mocks.openDialog).toHaveBeenCalledTimes(1));
    await waitFor(() =>
      expect(mocks.ipc.importHolidaysCsv).toHaveBeenCalledWith(
        'C:/in/holidays.csv',
      ),
    );
    expect(await screen.findByDisplayValue('Lễ nhập')).toBeInTheDocument();
    expect(screen.getByDisplayValue('2026-12-16')).toBeInTheDocument();
    expect(screen.queryByDisplayValue('文化の日')).not.toBeInTheDocument();
  });

  it('keeps the existing list and reports line/column details when CSV import fails', async () => {
    mocks.ipc.listHolidays.mockResolvedValue(
      config([{ date: '2026-11-03', name: '文化の日' }]),
    );
    mocks.openDialog.mockResolvedValue('C:/in/invalid_holidays.csv');
    mocks.ipc.importHolidaysCsv.mockRejectedValue({
      code: 'CSV_IMPORT_INVALID',
      message: 'raw backend message',
      details: [
        {
          line: 2,
          column: 'date',
          field: 'date',
          reason: 'Ngày không hợp lệ.',
        },
      ],
    });

    render(<App />);
    expect(await screen.findByDisplayValue('文化の日')).toBeInTheDocument();

    await userEvent.click(
      screen.getByRole('button', { name: SETTINGS_MESSAGES.importCsv }),
    );

    expect(
      await screen.findByText('Dòng 2, cột date: Ngày không hợp lệ.'),
    ).toBeInTheDocument();
    expect(screen.getByDisplayValue('文化の日')).toBeInTheDocument();
    expect(screen.getByDisplayValue('2026-11-03')).toBeInTheDocument();
  });

  it('keeps unsaved working lists for both tabs when switching between Settings tabs', async () => {
    mocks.ipc.listEmployeeMappings.mockResolvedValue([
      { shortName: 'HungNV', fullName: 'Nguyen Viet Hung', role: 'SE' },
    ]);
    mocks.ipc.listHolidays.mockResolvedValue(
      config([{ date: '2026-11-03', name: '文化の日' }]),
    );
    window.history.replaceState(null, '', '/#/settings/mapping');

    render(<App />);
    const shortInput = await screen.findByDisplayValue('HungNV');
    await userEvent.clear(shortInput);
    await userEvent.type(shortInput, 'ChangedNV');

    await userEvent.click(
      screen.getByRole('link', { name: SETTINGS_MESSAGES.holidaysTab }),
    );
    expect(await screen.findByDisplayValue('文化の日')).toBeInTheDocument();
    const holidayName = screen.getByDisplayValue('文化の日');
    await userEvent.clear(holidayName);
    await userEvent.type(holidayName, 'Đã sửa');

    await userEvent.click(
      screen.getByRole('link', { name: SETTINGS_MESSAGES.mappingTab }),
    );
    expect(await screen.findByDisplayValue('ChangedNV')).toBeInTheDocument();

    await userEvent.click(
      screen.getByRole('link', { name: SETTINGS_MESSAGES.holidaysTab }),
    );
    expect(await screen.findByDisplayValue('Đã sửa')).toBeInTheDocument();
    expect(
      screen.getByText(SETTINGS_MESSAGES.unsavedChanges),
    ).toBeInTheDocument();
    expect(
      screen.getByText(SETTINGS_MESSAGES.unsavedChanges).closest('[role="status"]'),
    ).not.toBeNull();
  });
});
