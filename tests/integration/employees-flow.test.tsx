import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { EmployeeMapping } from '@/models/generated/bindings';
import { UI_MESSAGES } from '@/constants/ui';

const mocks = vi.hoisted(() => ({
  ipc: {
    importTimelogFiles: vi.fn(),
    removeTimelogFile: vi.fn(),
    clearTimelogFiles: vi.fn(),
    getTimelogSession: vi.fn(),
    listEmployeeMappings: vi.fn(),
    saveEmployeeMappings: vi.fn(),
    getAppDefaults: vi.fn(),
    getHolidayConfig: vi.fn(),
    saveHolidayConfig: vi.fn(),
    previewReportCalendar: vi.fn(),
    exportExcelReport: vi.fn(),
  },
  openDialog: vi.fn(),
  listen: vi.fn(),
}));

vi.mock('@/services/ipc', () => mocks.ipc);
vi.mock('@tauri-apps/plugin-dialog', () => ({
  open: mocks.openDialog,
}));
vi.mock('@tauri-apps/api/event', () => ({
  listen: mocks.listen,
}));

import App from '@/App';

const emptyView = { files: [], warnings: [], summaries: [] };

describe('employees flow integration', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.history.replaceState(null, '', '/#/employees');
    mocks.openDialog.mockResolvedValue(null);
    mocks.listen.mockResolvedValue(() => {});
    mocks.ipc.getTimelogSession.mockResolvedValue(emptyView);
    mocks.ipc.listEmployeeMappings.mockResolvedValue([]);
  });

  it('adds, edits, deletes, saves and reloads persisted mappings', async () => {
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
      await screen.findByRole('heading', {
        name: UI_MESSAGES.employeesPageTitle,
      }),
    ).toBeInTheDocument();
    await screen.findByText(UI_MESSAGES.employeesEmptyTitle);

    // Add two employees, one with an empty role.
    await userEvent.click(
      screen.getAllByRole('button', { name: UI_MESSAGES.addEmployee })[0],
    );
    await userEvent.type(
      await screen.findByLabelText(UI_MESSAGES.employeeShortName),
      'HungNV',
    );
    await userEvent.type(
      screen.getByLabelText(UI_MESSAGES.employeeFullName),
      'Nguyen Viet Hung',
    );
    await userEvent.type(
      screen.getByLabelText(UI_MESSAGES.employeeRole),
      'SE',
    );
    await userEvent.click(
      screen.getByRole('button', { name: UI_MESSAGES.confirm }),
    );

    await userEvent.click(
      screen.getAllByRole('button', { name: UI_MESSAGES.addEmployee })[0],
    );
    await userEvent.type(
      await screen.findByLabelText(UI_MESSAGES.employeeShortName),
      'AnhQTV',
    );
    await userEvent.type(
      screen.getByLabelText(UI_MESSAGES.employeeFullName),
      'Tran Quoc Anh',
    );
    await userEvent.click(
      screen.getByRole('button', { name: UI_MESSAGES.confirm }),
    );

    // Edit the first row's role.
    await userEvent.click(screen.getByRole('button', { name: /Sửa HungNV/ }));
    const roleInput = await screen.findByLabelText(UI_MESSAGES.employeeRole);
    await userEvent.clear(roleInput);
    await userEvent.type(roleInput, 'Lead');
    await userEvent.click(
      screen.getByRole('button', { name: UI_MESSAGES.confirm }),
    );

    // Delete the second row.
    await userEvent.click(screen.getByRole('button', { name: /Xóa AnhQTV/ }));
    await userEvent.click(
      screen.getByRole('button', { name: UI_MESSAGES.employeeDeleteConfirm }),
    );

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

    // Simulate reopening the page: loading returns the persisted data.
    unmount();
    mocks.ipc.listEmployeeMappings.mockResolvedValue(persisted);
    render(<App />);
    expect(await screen.findByText('HungNV')).toBeInTheDocument();
    expect(screen.getByText('Lead')).toBeInTheDocument();
    expect(screen.queryByText('AnhQTV')).not.toBeInTheDocument();
  });

  it('shows validation errors and keeps state when validation fails', async () => {
    render(<App />);
    await screen.findByText(UI_MESSAGES.employeesEmptyTitle);

    await userEvent.click(
      screen.getAllByRole('button', { name: UI_MESSAGES.addEmployee })[0],
    );
    await userEvent.type(
      await screen.findByLabelText(UI_MESSAGES.employeeShortName),
      'Bad/Name',
    );
    await userEvent.type(
      screen.getByLabelText(UI_MESSAGES.employeeFullName),
      'Nguyen Van A',
    );
    await userEvent.click(
      screen.getByRole('button', { name: UI_MESSAGES.confirm }),
    );

    const saveButton = screen.getByRole('button', {
      name: UI_MESSAGES.saveMappings,
    });
    await waitFor(() => expect(saveButton).toBeEnabled());
    await userEvent.click(saveButton);

    expect(
      await screen.findByText(/ký tự không hợp lệ cho tên sheet/),
    ).toBeInTheDocument();
    expect(mocks.ipc.saveEmployeeMappings).not.toHaveBeenCalled();
    expect(screen.getByText('Bad/Name')).toBeInTheDocument();
  });
});
