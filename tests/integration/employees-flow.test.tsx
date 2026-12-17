import { render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { UI_MESSAGES } from '@/constants/ui';
import { SETTINGS_MESSAGES } from '@/constants/settings';
import type { EmployeeMapping } from '@/models/generated/bindings';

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

const savedMappings: EmployeeMapping[] = [
  { shortName: 'HungNV', fullName: 'Nguyen Viet Hung', role: 'SE' },
];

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

describe('Settings mapping flow integration', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.history.replaceState(null, '', '/#/settings/mapping');
    mocks.openDialog.mockResolvedValue(null);
    mocks.saveDialog.mockResolvedValue(null);
    mocks.listen.mockResolvedValue(() => {});
    mocks.ipc.getTimelogSession.mockResolvedValue(emptyView);
    mocks.ipc.importTimelogFiles.mockResolvedValue(emptyView);
    mocks.ipc.removeTimelogFile.mockResolvedValue(emptyView);
    mocks.ipc.clearTimelogFiles.mockResolvedValue(emptyView);
    mocks.ipc.listHolidays.mockResolvedValue({ version: 2, holidays: [] });
    mocks.ipc.listEmployeeMappings.mockResolvedValue([]);
  });

  it('adds, edits, deletes inline, saves and reloads persisted mappings', async () => {
    let persisted: EmployeeMapping[] = [];
    mocks.ipc.saveEmployeeMappings.mockImplementation(
      async (mappings: EmployeeMapping[]) => {
        persisted = mappings.map((mapping) => ({
          shortName: mapping.shortName.trim(),
          fullName: mapping.fullName.trim(),
          role: mapping.role.trim(),
        }));
        return persisted;
      },
    );

    const { unmount } = render(<App />);
    expect(
      await screen.findByRole('heading', { name: SETTINGS_MESSAGES.pageTitle }),
    ).toBeInTheDocument();
    await screen.findByText(SETTINGS_MESSAGES.mappingEmptyTitle);

    // Add the first row inline and type all three fields.
    await userEvent.click(
      screen.getAllByRole('button', {
        name: SETTINGS_MESSAGES.addMappingRow,
      })[0],
    );
    await waitFor(() =>
      expect(
        screen.getAllByLabelText(new RegExp(UI_MESSAGES.employeeShortName)),
      ).toHaveLength(1),
    );
    await userEvent.type(
      screen.getAllByLabelText(new RegExp(UI_MESSAGES.employeeShortName))[0],
      'HungNV',
    );
    await userEvent.type(
      screen.getAllByLabelText(new RegExp(UI_MESSAGES.employeeFullName))[0],
      'Nguyen Viet Hung',
    );
    await userEvent.type(
      screen.getAllByLabelText(new RegExp(UI_MESSAGES.employeeRole))[0],
      'SE',
    );

    // Add a second row inline with an empty role.
    await userEvent.click(
      screen.getByRole('button', { name: SETTINGS_MESSAGES.addMappingRow }),
    );
    await waitFor(() =>
      expect(
        screen.getAllByLabelText(new RegExp(UI_MESSAGES.employeeShortName)),
      ).toHaveLength(2),
    );
    await userEvent.type(
      screen.getAllByLabelText(new RegExp(UI_MESSAGES.employeeShortName))[1],
      'AnhQTV',
    );
    await userEvent.type(
      screen.getAllByLabelText(new RegExp(UI_MESSAGES.employeeFullName))[1],
      'Tran Quoc Anh',
    );

    // Edit the first row's role inline.
    const roleInputs = screen.getAllByLabelText(
      new RegExp(UI_MESSAGES.employeeRole),
    );
    await userEvent.clear(roleInputs[0]);
    await userEvent.type(roleInputs[0], 'Lead');

    // Delete the second row with confirmation.
    await userEvent.click(screen.getByRole('button', { name: /Xóa AnhQTV/ }));
    expect(await screen.findByRole('dialog')).toBeInTheDocument();
    await confirmDialogWithMatchingLabel();
    await waitFor(() => {
      expect(screen.queryByDisplayValue('AnhQTV')).not.toBeInTheDocument();
    });

    await userEvent.click(
      screen.getByRole('button', { name: UI_MESSAGES.saveMappings }),
    );
    await waitFor(() => {
      expect(mocks.ipc.saveEmployeeMappings).toHaveBeenCalledWith([
        { shortName: 'HungNV', fullName: 'Nguyen Viet Hung', role: 'Lead' },
      ]);
    });
    expect(persisted).toEqual([
      { shortName: 'HungNV', fullName: 'Nguyen Viet Hung', role: 'Lead' },
    ]);

    // Reopening the page loads persisted data into inline inputs.
    unmount();
    mocks.ipc.listEmployeeMappings.mockResolvedValue(persisted);
    render(<App />);
    expect(await screen.findByDisplayValue('HungNV')).toBeInTheDocument();
    expect(screen.getByDisplayValue('Nguyen Viet Hung')).toBeInTheDocument();
    expect(screen.getByDisplayValue('Lead')).toBeInTheDocument();
    expect(screen.queryByDisplayValue('AnhQTV')).not.toBeInTheDocument();
  });

  it('validates empty, duplicate and forbidden names inline without calling save', async () => {
    render(<App />);
    await screen.findByText(SETTINGS_MESSAGES.mappingEmptyTitle);

    await userEvent.click(
      screen.getAllByRole('button', {
        name: SETTINGS_MESSAGES.addMappingRow,
      })[0],
    );
    await waitFor(() =>
      expect(
        screen.getAllByLabelText(new RegExp(UI_MESSAGES.employeeShortName)),
      ).toHaveLength(1),
    );
    await userEvent.type(
      screen.getAllByLabelText(new RegExp(UI_MESSAGES.employeeShortName))[0],
      'Bad/Name',
    );
    await userEvent.type(
      screen.getAllByLabelText(new RegExp(UI_MESSAGES.employeeFullName))[0],
      'Nguyen Van A',
    );

    await userEvent.click(
      screen.getByRole('button', { name: SETTINGS_MESSAGES.addMappingRow }),
    );
    await waitFor(() =>
      expect(
        screen.getAllByLabelText(new RegExp(UI_MESSAGES.employeeShortName)),
      ).toHaveLength(2),
    );
    await userEvent.type(
      screen.getAllByLabelText(new RegExp(UI_MESSAGES.employeeShortName))[1],
      'Dup',
    );
    await userEvent.type(
      screen.getAllByLabelText(new RegExp(UI_MESSAGES.employeeFullName))[1],
      'User 1',
    );

    await userEvent.click(
      screen.getByRole('button', { name: SETTINGS_MESSAGES.addMappingRow }),
    );
    await waitFor(() =>
      expect(
        screen.getAllByLabelText(new RegExp(UI_MESSAGES.employeeShortName)),
      ).toHaveLength(3),
    );
    await userEvent.type(
      screen.getAllByLabelText(new RegExp(UI_MESSAGES.employeeShortName))[2],
      'dup',
    );
    await userEvent.type(
      screen.getAllByLabelText(new RegExp(UI_MESSAGES.employeeFullName))[2],
      'User 2',
    );

    // Empty full name in the last visible row via editing the second row.
    const fullInputs = screen.getAllByLabelText(
      new RegExp(UI_MESSAGES.employeeFullName),
    );
    await userEvent.clear(fullInputs[2]);

    await userEvent.click(
      screen.getByRole('button', { name: UI_MESSAGES.saveMappings }),
    );

    await waitFor(() => expect(mocks.ipc.saveEmployeeMappings).not.toHaveBeenCalled());
    const shortInputs = screen.getAllByLabelText(
      new RegExp(UI_MESSAGES.employeeShortName),
    );
    expect(shortInputs[0]).toHaveAttribute('aria-invalid', 'true');
    expect(shortInputs[2]).toHaveAttribute('aria-invalid', 'true');
    expect(fullInputs[2]).toHaveAttribute('aria-invalid', 'true');
    expect(screen.getAllByRole('alert').length).toBeGreaterThan(0);
    expect(screen.getByDisplayValue('Bad/Name')).toBeInTheDocument();
  });

  it('exports CSV via a save dialog and shows the numbered output file name', async () => {
    mocks.ipc.listEmployeeMappings.mockResolvedValue(savedMappings);
    mocks.saveDialog.mockResolvedValue('C:/out/employee_mappings.csv');
    mocks.ipc.exportEmployeeMappingsCsv.mockResolvedValue({
      path: 'C:/out/employee_mappings(1).csv',
      fileName: 'employee_mappings(1).csv',
    });

    render(<App />);
    expect(await screen.findByDisplayValue('HungNV')).toBeInTheDocument();

    await userEvent.click(
      screen.getByRole('button', { name: SETTINGS_MESSAGES.exportCsv }),
    );

    await waitFor(() => expect(mocks.saveDialog).toHaveBeenCalledTimes(1));
    await waitFor(() =>
      expect(mocks.ipc.exportEmployeeMappingsCsv).toHaveBeenCalledWith(
        'C:/out/employee_mappings.csv',
        savedMappings,
      ),
    );
    expect(
      await screen.findByText(/employee_mappings\(1\)\.csv/),
    ).toBeInTheDocument();
  });

  it('imports a valid CSV and replaces the entire working list', async () => {
    mocks.ipc.listEmployeeMappings.mockResolvedValue([
      ...savedMappings,
      { shortName: 'AnhQTV', fullName: 'Tran Quoc Anh', role: '' },
    ]);
    mocks.openDialog.mockResolvedValue('C:/in/employee_mappings.csv');
    const imported: EmployeeMapping[] = [
      { shortName: 'LanNTT', fullName: 'Nguyen Thi Lan', role: 'QA' },
    ];
    mocks.ipc.importEmployeeMappingsCsv.mockResolvedValue(imported);

    render(<App />);
    expect(await screen.findByDisplayValue('HungNV')).toBeInTheDocument();

    await userEvent.click(
      screen.getByRole('button', { name: SETTINGS_MESSAGES.importCsv }),
    );

    await waitFor(() => expect(mocks.openDialog).toHaveBeenCalledTimes(1));
    await waitFor(() =>
      expect(mocks.ipc.importEmployeeMappingsCsv).toHaveBeenCalledWith(
        'C:/in/employee_mappings.csv',
      ),
    );
    expect(await screen.findByDisplayValue('LanNTT')).toBeInTheDocument();
    expect(screen.getByDisplayValue('Nguyen Thi Lan')).toBeInTheDocument();
    expect(screen.getByDisplayValue('QA')).toBeInTheDocument();
    expect(screen.queryByDisplayValue('HungNV')).not.toBeInTheDocument();
    expect(screen.queryByDisplayValue('AnhQTV')).not.toBeInTheDocument();
  });

  it('warns before leaving Settings with unsaved changes and preserves them on stay', async () => {
    mocks.ipc.listEmployeeMappings.mockResolvedValue(savedMappings);

    render(<App />);
    const shortInput = await screen.findByDisplayValue('HungNV');
    await userEvent.clear(shortInput);
    await userEvent.type(shortInput, 'ChangedNV');
    expect(
      screen.getByText(SETTINGS_MESSAGES.unsavedChanges),
    ).toBeInTheDocument();

    const navigation = screen.getByRole('navigation', {
      name: UI_MESSAGES.navigationLabel,
    });
    const timelogLink = within(navigation).getByRole('link', {
      name: /Timelog/i,
    });
    await userEvent.click(timelogLink);

    let dialog = await screen.findByRole('dialog');
    expect(dialog).toHaveTextContent(SETTINGS_MESSAGES.leaveTitle);
    expect(dialog).toHaveTextContent(SETTINGS_MESSAGES.leaveMessage);
    await userEvent.click(
      within(dialog).getByRole('button', {
        name: SETTINGS_MESSAGES.leaveCancel,
      }),
    );
    await waitFor(() =>
      expect(screen.queryByRole('dialog')).not.toBeInTheDocument(),
    );
    expect(window.location.hash).toBe('#/settings/mapping');
    expect(screen.getByDisplayValue('ChangedNV')).toBeInTheDocument();

    await userEvent.click(timelogLink);
    dialog = await screen.findByRole('dialog');
    await userEvent.click(
      within(dialog).getByRole('button', {
        name: SETTINGS_MESSAGES.leaveConfirm,
      }),
    );
    expect(
      await screen.findByRole('heading', {
        name: UI_MESSAGES.timelogPageTitle,
      }),
    ).toBeInTheDocument();
    await waitFor(() => expect(window.location.hash).toBe('#/timelog'));
    expect(mocks.ipc.saveEmployeeMappings).not.toHaveBeenCalled();
  });

  it('supports keyboard focus order and ARIA error wiring in the inline mapping form', async () => {
    const data = savedMappings;
    mocks.ipc.listEmployeeMappings.mockResolvedValue(data);
    render(<App />);
    const shortInput = await screen.findByDisplayValue('HungNV');
    expect(shortInput).toHaveAccessibleName(
      new RegExp(UI_MESSAGES.employeeShortName),
    );
    await userEvent.clear(shortInput);
    await userEvent.click(
      screen.getByRole('button', { name: UI_MESSAGES.saveMappings }),
    );

    await waitFor(() => {
      expect(shortInput).toHaveAttribute('aria-invalid', 'true');
    });
    const describedBy = shortInput.getAttribute('aria-describedby');
    expect(describedBy).toBeTruthy();
    expect(document.getElementById(describedBy!)).toHaveAttribute('role', 'alert');
    expect(mocks.ipc.saveEmployeeMappings).not.toHaveBeenCalled();

    const fullInput = screen.getAllByLabelText(
      new RegExp(UI_MESSAGES.employeeFullName),
    )[0];
    shortInput.focus();
    await userEvent.tab();
    expect(fullInput).toHaveFocus();
  });

  it('reports CSV import errors with line/column details and keeps the existing list', async () => {
    mocks.ipc.listEmployeeMappings.mockResolvedValue(savedMappings);
    mocks.openDialog.mockResolvedValue('C:/in/invalid_mappings.csv');
    mocks.ipc.importEmployeeMappingsCsv.mockRejectedValue({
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

    render(<App />);
    expect(await screen.findByDisplayValue('HungNV')).toBeInTheDocument();

    await userEvent.click(
      screen.getByRole('button', { name: SETTINGS_MESSAGES.importCsv }),
    );

    expect(
      await screen.findByText(
        'Dòng 3, cột short_name: short_name bị trùng với dòng 2 (không phân biệt hoa thường).',
      ),
    ).toBeInTheDocument();
    expect(
      screen.getByText('Dòng 4, cột full_name: Tên thật không được để trống.'),
    ).toBeInTheDocument();
    expect(screen.getByDisplayValue('HungNV')).toBeInTheDocument();
    expect(screen.queryByDisplayValue('LanNTT')).not.toBeInTheDocument();
  });
});
