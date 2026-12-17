import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';
import { UI_MESSAGES } from '@/constants/ui';
import { SETTINGS_MESSAGES } from '@/constants/settings';
import type { EmployeeMapping } from '@/models/generated/bindings';
import { InlineMappingTable } from '@/components/settings/InlineMappingTable';

const mappings: EmployeeMapping[] = [
  { shortName: 'HungNV', fullName: 'Nguyen Viet Hung', role: 'SE' },
  { shortName: 'AnhQTV', fullName: 'Tran Quoc Anh', role: '' },
];

describe('settings inline mapping components', () => {
  it('renders editable inputs for every row and lets add append inline without a modal form', async () => {
    const onAdd = vi.fn();
    const onUpdate = vi.fn();
    const onRemove = vi.fn();
    render(
      <InlineMappingTable
        mappings={mappings}
        onAdd={onAdd}
        onUpdate={onUpdate}
        onRemove={onRemove}
      />,
    );

    const shortInputs = screen.getAllByLabelText(
      new RegExp(UI_MESSAGES.employeeShortName),
    );
    const fullInputs = screen.getAllByLabelText(
      new RegExp(UI_MESSAGES.employeeFullName),
    );
    const roleInputs = screen.getAllByLabelText(
      new RegExp(UI_MESSAGES.employeeRole),
    );
    expect(shortInputs).toHaveLength(2);
    expect(shortInputs[0]).toHaveValue('HungNV');
    expect(fullInputs[0]).toHaveValue('Nguyen Viet Hung');
    expect(roleInputs[0]).toHaveValue('SE');
    expect(roleInputs[1]).toHaveValue('');

    await userEvent.click(
      screen.getByRole('button', { name: SETTINGS_MESSAGES.addMappingRow }),
    );
    expect(onAdd).toHaveBeenCalledTimes(1);
    // Inline editing has no add/edit dialog.
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  });

  it('shows an actionable empty state and keeps the list editable when empty', async () => {
    const onAdd = vi.fn();
    render(
      <InlineMappingTable
        mappings={[]}
        onAdd={onAdd}
        onUpdate={vi.fn()}
        onRemove={vi.fn()}
      />,
    );

    expect(
      screen.getByText(SETTINGS_MESSAGES.mappingEmptyTitle),
    ).toBeInTheDocument();
    const addButtons = screen.getAllByRole('button', {
      name: SETTINGS_MESSAGES.addMappingRow,
    });
    await userEvent.click(addButtons[0]);
    expect(onAdd).toHaveBeenCalledTimes(1);
  });

  it('names the deleted employee in the confirmation dialog and cancels safely', async () => {
    const onRemove = vi.fn();
    render(
      <InlineMappingTable
        mappings={mappings}
        onAdd={vi.fn()}
        onUpdate={vi.fn()}
        onRemove={onRemove}
      />,
    );

    await userEvent.click(screen.getByRole('button', { name: /Xóa AnhQTV/ }));
    const dialog = await screen.findByRole('dialog');
    expect(within(dialog).getByText(/AnhQTV/)).toBeInTheDocument();
    await userEvent.click(
      within(dialog).getByRole('button', { name: UI_MESSAGES.cancel }),
    );
    expect(onRemove).not.toHaveBeenCalled();
    expect(screen.getByDisplayValue('AnhQTV')).toBeInTheDocument();
  });

  it('marks invalid cells with aria-invalid and role=alert error messages', () => {
    render(
      <InlineMappingTable
        mappings={mappings}
        fieldErrors={[
          { index: 0, field: 'shortName', reason: 'Tên viết tắt bị trùng.' },
          { index: 1, field: 'fullName', reason: 'Tên thật không được để trống.' },
        ]}
        onAdd={vi.fn()}
        onUpdate={vi.fn()}
        onRemove={vi.fn()}
      />,
    );

    const shortInput = screen.getAllByLabelText(
      new RegExp(UI_MESSAGES.employeeShortName),
    )[0];
    expect(shortInput).toHaveAttribute('aria-invalid', 'true');
    expect(shortInput.getAttribute('aria-describedby')).toBeTruthy();
    const fullInput = screen.getAllByLabelText(
      new RegExp(UI_MESSAGES.employeeFullName),
    )[1];
    expect(fullInput).toHaveAttribute('aria-invalid', 'true');
    expect(screen.getByText('Tên viết tắt bị trùng.').closest('[role="alert"]')).not.toBeNull();
    expect(
      screen.getByText('Tên thật không được để trống.').closest('[role="alert"]'),
    ).not.toBeNull();
  });
});
