import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { APP_ERROR_MESSAGES, UI_MESSAGES } from '@/constants/ui';
import type { EmployeeMapping } from '@/models/generated/bindings';

const ipcMocks = vi.hoisted(() => ({
  listEmployeeMappings: vi.fn(),
  saveEmployeeMappings: vi.fn(),
}));

vi.mock('@/services/ipc', () => ipcMocks);

import EmployeesPage from '@/pages/EmployeesPage';

const savedMappings: EmployeeMapping[] = [
  { shortName: 'HungNV', fullName: 'Nguyen Viet Hung', role: 'SE' },
  { shortName: 'AnhQTV', fullName: 'Tran Quoc Anh', role: '' },
];

async function fillForm(shortName: string, fullName: string, role: string) {
  const shortInput = await screen.findByLabelText(
    UI_MESSAGES.employeeShortName,
  );
  const fullInput = screen.getByLabelText(UI_MESSAGES.employeeFullName);
  const roleInput = screen.getByLabelText(UI_MESSAGES.employeeRole);
  await userEvent.clear(shortInput);
  if (shortName) {
    await userEvent.type(shortInput, shortName);
  }
  await userEvent.clear(fullInput);
  if (fullName) {
    await userEvent.type(fullInput, fullName);
  }
  await userEvent.clear(roleInput);
  if (role) {
    await userEvent.type(roleInput, role);
  }
  await userEvent.click(
    screen.getByRole('button', { name: UI_MESSAGES.confirm }),
  );
}

describe('employees page components', () => {
  beforeEach(() => {
    ipcMocks.listEmployeeMappings.mockReset();
    ipcMocks.saveEmployeeMappings.mockReset();
  });

  it('loads and renders the existing mappings', async () => {
    ipcMocks.listEmployeeMappings.mockResolvedValue(savedMappings);
    render(<EmployeesPage />);

    expect(await screen.findByText('HungNV')).toBeInTheDocument();
    expect(screen.getByText('Nguyen Viet Hung')).toBeInTheDocument();
    expect(screen.getByText('SE')).toBeInTheDocument();
    expect(screen.getByText('AnhQTV')).toBeInTheDocument();
    expect(ipcMocks.listEmployeeMappings).toHaveBeenCalledTimes(1);
  });

  it('shows client validation for empty and duplicate values and does not call save', async () => {
    ipcMocks.listEmployeeMappings.mockResolvedValue([]);
    render(<EmployeesPage />);
    expect(
      await screen.findByText(UI_MESSAGES.employeesEmptyTitle),
    ).toBeInTheDocument();

    await userEvent.click(
      screen.getAllByRole('button', { name: UI_MESSAGES.addEmployee })[0],
    );
    await fillForm('Dup', 'User One', '');
    await userEvent.click(
      screen.getAllByRole('button', { name: UI_MESSAGES.addEmployee })[0],
    );
    await fillForm('dup', 'User Two', '');
    await userEvent.click(
      screen.getAllByRole('button', { name: UI_MESSAGES.addEmployee })[0],
    );
    await fillForm('', '', '');

    const saveButton = screen.getByRole('button', {
      name: UI_MESSAGES.saveMappings,
    });
    await waitFor(() => expect(saveButton).toBeEnabled());
    await userEvent.click(saveButton);

    expect(ipcMocks.saveEmployeeMappings).not.toHaveBeenCalled();
    expect(
      await screen.findByText(APP_ERROR_MESSAGES.MAPPING_INVALID),
    ).toBeInTheDocument();
    expect(
      screen.getByText(/Tên viết tắt bị trùng với bản ghi 1/),
    ).toBeInTheDocument();
    expect(
      screen.getByText('Tên viết tắt không được để trống.'),
    ).toBeInTheDocument();
    expect(
      screen.getByText('Tên thật không được để trống.'),
    ).toBeInTheDocument();
  });

  it('saves a mapping with an empty role and renders the backend-normalized result', async () => {
    ipcMocks.listEmployeeMappings.mockResolvedValue([]);
    ipcMocks.saveEmployeeMappings.mockResolvedValue([
      { shortName: 'HungNV', fullName: 'Nguyen Viet Hung', role: '' },
    ]);
    render(<EmployeesPage />);
    await screen.findByText(UI_MESSAGES.employeesEmptyTitle);

    await userEvent.click(
      screen.getAllByRole('button', { name: UI_MESSAGES.addEmployee })[0],
    );
    await fillForm('  HungNV ', ' Nguyen Viet Hung ', '');

    const saveButton = screen.getByRole('button', {
      name: UI_MESSAGES.saveMappings,
    });
    await waitFor(() => expect(saveButton).toBeEnabled());
    await userEvent.click(saveButton);

    await waitFor(() => {
      expect(ipcMocks.saveEmployeeMappings).toHaveBeenCalledWith([
        { shortName: '  HungNV ', fullName: ' Nguyen Viet Hung ', role: '' },
      ]);
    });
    expect(await screen.findByText('HungNV')).toBeInTheDocument();
    expect(screen.queryByText('  HungNV ')).not.toBeInTheDocument();
    expect(screen.getByText('Nguyen Viet Hung')).toBeInTheDocument();
  });

  it('displays backend MAPPING_INVALID errors by field', async () => {
    ipcMocks.listEmployeeMappings.mockResolvedValue([
      { shortName: 'HungNV', fullName: 'Nguyen Viet Hung', role: 'SE' },
    ]);
    ipcMocks.saveEmployeeMappings.mockRejectedValue({
      code: 'MAPPING_INVALID',
      message: 'backend raw message',
      details: [
        {
          index: 0,
          field: 'shortName',
          reason: 'Tên viết tắt bị trùng với bản ghi khác.',
        },
      ],
    });
    render(<EmployeesPage />);
    await screen.findByText('HungNV');

    await userEvent.click(screen.getByRole('button', { name: /Sửa HungNV/ }));
    const shortInput = await screen.findByLabelText(
      UI_MESSAGES.employeeShortName,
    );
    await userEvent.clear(shortInput);
    await userEvent.type(shortInput, 'HungNV2');
    await userEvent.click(
      screen.getByRole('button', { name: UI_MESSAGES.confirm }),
    );

    const saveButton = screen.getByRole('button', {
      name: UI_MESSAGES.saveMappings,
    });
    await waitFor(() => expect(saveButton).toBeEnabled());
    await userEvent.click(saveButton);

    expect(
      await screen.findByText(APP_ERROR_MESSAGES.MAPPING_INVALID),
    ).toBeInTheDocument();
    expect(
      await screen.findByText('Tên viết tắt bị trùng với bản ghi khác.'),
    ).toBeInTheDocument();
  });

  it('confirms before deleting a mapping', async () => {
    ipcMocks.listEmployeeMappings.mockResolvedValue(savedMappings);
    render(<EmployeesPage />);
    await screen.findByText('HungNV');

    await userEvent.click(screen.getByRole('button', { name: /Xóa HungNV/ }));
    expect(
      await screen.findByText(UI_MESSAGES.employeeDeleteTitle),
    ).toBeInTheDocument();
    await userEvent.click(
      screen.getByRole('button', { name: UI_MESSAGES.employeeDeleteConfirm }),
    );
    await waitFor(() => {
      expect(screen.queryByText('HungNV')).not.toBeInTheDocument();
    });
    expect(screen.getByText('AnhQTV')).toBeInTheDocument();
  });
});
