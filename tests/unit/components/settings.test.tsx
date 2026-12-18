import { render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter } from 'react-router-dom';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { UI_MESSAGES } from '@/constants/ui';
import { SETTINGS_MESSAGES } from '@/constants/settings';
import type { EmployeeMapping, Holiday } from '@/models/generated/bindings';

const dialogMocks = vi.hoisted(() => ({
  save: vi.fn(),
  open: vi.fn(),
}));

vi.mock('@tauri-apps/plugin-dialog', () => ({
  save: dialogMocks.save,
  open: dialogMocks.open,
}));

import { CsvTransferButtons } from '@/components/settings/CsvTransferButtons';
import { InlineHolidayTable } from '@/components/settings/InlineHolidayTable';
import { InlineMappingTable } from '@/components/settings/InlineMappingTable';
import { SettingsSidebar } from '@/components/settings/SettingsSidebar';
import { pickDate } from '../../helpers/date-picker';

const mappings: EmployeeMapping[] = [
  { shortName: 'HungNV', fullName: 'Nguyen Viet Hung', role: 'SE' },
  { shortName: 'AnhQTV', fullName: 'Tran Quoc Anh', role: '' },
];

const holidays: Holiday[] = [
  { date: '2026-11-03', name: '文化の日' },
  { date: '2026-11-23', name: '勤労感謝の日' },
];

function deferred<T>() {
  let resolve!: (value: T) => void;
  let reject!: (reason?: unknown) => void;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

describe('settings components', () => {
  beforeEach(() => {
    dialogMocks.save.mockReset();
    dialogMocks.open.mockReset();
  });

  it('renders the SettingsSidebar with exactly two tabs and active state from the current route', () => {
    const { unmount } = render(
      <MemoryRouter initialEntries={['/settings/mapping']}>
        <SettingsSidebar />
      </MemoryRouter>,
    );

    const mappingLink = screen.getByRole('link', {
      name: SETTINGS_MESSAGES.mappingTab,
    });
    const holidaysLink = screen.getByRole('link', {
      name: SETTINGS_MESSAGES.holidaysTab,
    });
    expect(screen.getAllByRole('link')).toHaveLength(2);
    expect(mappingLink).toHaveAttribute('aria-current', 'page');
    expect(holidaysLink).not.toHaveAttribute('aria-current');
    expect(screen.getByRole('navigation', { name: SETTINGS_MESSAGES.sidebarLabel })).toBeInTheDocument();
    unmount();

    render(
      <MemoryRouter initialEntries={['/settings/holidays']}>
        <SettingsSidebar />
      </MemoryRouter>,
    );
    expect(
      screen.getByRole('link', { name: SETTINGS_MESSAGES.holidaysTab }),
    ).toHaveAttribute('aria-current', 'page');
    expect(
      screen.getByRole('link', { name: SETTINGS_MESSAGES.mappingTab }),
    ).not.toHaveAttribute('aria-current');
  });

  it('InlineMappingTable supports inline add/edit and confirms deletion before removing', async () => {
    const onAdd = vi.fn();
    const onUpdate = vi.fn();
    const onRemove = vi.fn();
    const user = userEvent.setup();
    const { rerender } = render(
      <InlineMappingTable
        mappings={mappings}
        onAdd={onAdd}
        onUpdate={onUpdate}
        onRemove={onRemove}
      />,
    );

    await user.click(
      screen.getByRole('button', { name: SETTINGS_MESSAGES.addMappingRow }),
    );
    expect(onAdd).toHaveBeenCalledTimes(1);

    const shortInputs = screen.getAllByLabelText(
      new RegExp(UI_MESSAGES.employeeShortName),
    );
    const fullInputs = screen.getAllByLabelText(
      new RegExp(UI_MESSAGES.employeeFullName),
    );
    const roleInputs = screen.getAllByLabelText(
      new RegExp(UI_MESSAGES.employeeRole),
    );
    await user.clear(shortInputs[0]);
    await user.type(shortInputs[0], 'HungNV2');
    expect(onUpdate).toHaveBeenLastCalledWith(0, {
      shortName: 'HungNV2',
      fullName: 'Nguyen Viet Hung',
      role: 'SE',
    });
    await user.clear(roleInputs[1]);
    await user.type(roleInputs[1], 'Lead');
    expect(onUpdate).toHaveBeenLastCalledWith(1, {
      shortName: 'AnhQTV',
      fullName: 'Tran Quoc Anh',
      role: 'Lead',
    });
    expect(fullInputs).toHaveLength(2);

    await user.click(screen.getByRole('button', { name: /Xóa HungNV/ }));
    let dialog = await screen.findByRole('dialog');
    expect(within(dialog).getByText(/HungNV/)).toBeInTheDocument();
    await user.click(
      within(dialog).getByRole('button', { name: UI_MESSAGES.cancel }),
    );
    expect(onRemove).not.toHaveBeenCalled();
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();

    await user.click(screen.getByRole('button', { name: /Xóa HungNV/ }));
    dialog = await screen.findByRole('dialog');
    await user.click(
      within(dialog)
        .getAllByRole('button')
        .find(
          (button) =>
            /xóa|xác nhận|đồng ý/i.test(button.textContent ?? '') &&
            button.textContent !== UI_MESSAGES.cancel,
        )!,
    );
    expect(onRemove).toHaveBeenCalledWith(0);

    // Field errors are rendered inline with accessible invalid/describedby markers.
    rerender(
      <InlineMappingTable
        mappings={mappings}
        fieldErrors={[
          { index: 0, field: 'shortName', reason: 'Tên viết tắt bị trùng.' },
        ]}
        onAdd={onAdd}
        onUpdate={onUpdate}
        onRemove={onRemove}
      />,
    );
    const invalidShortInput = screen.getAllByLabelText(
      new RegExp(UI_MESSAGES.employeeShortName),
    )[0];
    expect(invalidShortInput).toHaveAttribute('aria-invalid', 'true');
    const describedBy = invalidShortInput.getAttribute('aria-describedby');
    expect(describedBy).toBeTruthy();
    expect(document.getElementById(describedBy!)).toHaveTextContent(
      'Tên viết tắt bị trùng.',
    );
    expect(
      screen.getByText('Tên viết tắt bị trùng.').closest('[role="alert"]'),
    ).not.toBeNull();
  });

  it('InlineHolidayTable supports inline add/edit, confirmation, errors and empty state', async () => {
    const onAdd = vi.fn();
    const onUpdate = vi.fn();
    const onRemove = vi.fn();
    const user = userEvent.setup();
    const { rerender } = render(
      <InlineHolidayTable
        holidays={holidays}
        onAdd={onAdd}
        onUpdate={onUpdate}
        onRemove={onRemove}
      />,
    );

    await user.click(
      screen.getByRole('button', { name: SETTINGS_MESSAGES.addHolidayRow }),
    );
    expect(onAdd).toHaveBeenCalledTimes(1);

    const dateInputs = screen.getAllByLabelText(
      new RegExp(SETTINGS_MESSAGES.holidayDateLabel),
    );
    const nameInputs = screen.getAllByLabelText(
      new RegExp(SETTINGS_MESSAGES.holidayNameLabel),
    );
    await pickDate(dateInputs[0], '2026-12-16');
    expect(onUpdate).toHaveBeenLastCalledWith(0, {
      date: '2026-12-16',
      name: '文化の日',
    });
    await user.clear(nameInputs[1]);
    await user.type(nameInputs[1], 'Tên mới');
    expect(onUpdate).toHaveBeenLastCalledWith(1, {
      date: '2026-11-23',
      name: 'Tên mới',
    });

    await user.click(
      screen.getByRole('button', { name: /Xóa.*2026-11-03/ }),
    );
    const dialog = await screen.findByRole('dialog');
    expect(within(dialog).getByText(/2026-11-03/)).toBeInTheDocument();
    await user.click(
      within(dialog)
        .getAllByRole('button')
        .find(
          (button) =>
            /xóa|xác nhận|đồng ý/i.test(button.textContent ?? '') &&
            button.textContent !== UI_MESSAGES.cancel,
        )!,
    );
    expect(onRemove).toHaveBeenCalledWith(0);

    rerender(
      <InlineHolidayTable
        holidays={holidays}
        fieldErrors={[
          { index: 1, field: 'name', reason: 'Tên ngày lễ không được để trống.' },
        ]}
        onAdd={onAdd}
        onUpdate={onUpdate}
        onRemove={onRemove}
      />,
    );
    const invalidNameInput = screen.getAllByLabelText(
      new RegExp(SETTINGS_MESSAGES.holidayNameLabel),
    )[1];
    expect(invalidNameInput).toHaveAttribute('aria-invalid', 'true');
    expect(invalidNameInput.getAttribute('aria-describedby')).toBeTruthy();
    expect(
      screen.getByText('Tên ngày lễ không được để trống.').closest('[role="alert"]'),
    ).not.toBeNull();

    rerender(
      <InlineHolidayTable
        holidays={[]}
        onAdd={onAdd}
        onUpdate={onUpdate}
        onRemove={onRemove}
      />,
    );
    expect(screen.getByText(SETTINGS_MESSAGES.holidaysEmptyTitle)).toBeInTheDocument();
  });

  it('CsvTransferButtons uses dialog paths, shows loading and renders numbered export results', async () => {
    dialogMocks.save.mockResolvedValue('C:/out/employee_mappings.csv');
    const pendingExport = deferred<{ path: string; fileName: string }>();
    const onExport = vi.fn(() => pendingExport.promise);
    const onImport = vi.fn().mockResolvedValue(true);

    render(
      <CsvTransferButtons
        defaultExportFileName="employee_mappings.csv"
        onExport={onExport}
        onImport={onImport}
      />,
    );

    await userEvent.click(
      screen.getByRole('button', { name: SETTINGS_MESSAGES.exportCsv }),
    );
    await waitFor(() => expect(dialogMocks.save).toHaveBeenCalledTimes(1));
    expect(dialogMocks.save).toHaveBeenCalledWith(
      expect.objectContaining({
        title: SETTINGS_MESSAGES.exportCsvDialogTitle,
        defaultPath: expect.stringContaining('employee_mappings.csv'),
      }),
    );
    await waitFor(() =>
      expect(onExport).toHaveBeenCalledWith('C:/out/employee_mappings.csv'),
    );

    const exportButton = screen.getByRole('button', {
      name: new RegExp(
        `${SETTINGS_MESSAGES.exportCsv}|${SETTINGS_MESSAGES.exportingCsv}`,
      ),
    });
    expect(exportButton).toBeDisabled();
    expect(screen.getByText(SETTINGS_MESSAGES.exportingCsv)).toBeInTheDocument();

    pendingExport.resolve({
      path: 'C:/out/employee_mappings(1).csv',
      fileName: 'employee_mappings(1).csv',
    });
    await waitFor(() =>
      expect(screen.getByText(/employee_mappings\(1\)\.csv/)).toBeInTheDocument(),
    );
    expect(exportButton).toBeEnabled();
  });

  it('CsvTransferButtons imports using the open dialog and shows import loading state', async () => {
    dialogMocks.open.mockResolvedValue('C:/in/holidays.csv');
    const pendingImport = deferred<boolean>();
    const onImport = vi.fn(() => pendingImport.promise);
    const onExport = vi.fn();

    render(
      <CsvTransferButtons
        defaultExportFileName="holidays.csv"
        onExport={onExport}
        onImport={onImport}
      />,
    );

    await userEvent.click(
      screen.getByRole('button', { name: SETTINGS_MESSAGES.importCsv }),
    );
    await waitFor(() => expect(dialogMocks.open).toHaveBeenCalledTimes(1));
    expect(dialogMocks.open).toHaveBeenCalledWith(
      expect.objectContaining({
        title: SETTINGS_MESSAGES.importCsvDialogTitle,
        multiple: false,
      }),
    );
    await waitFor(() =>
      expect(onImport).toHaveBeenCalledWith('C:/in/holidays.csv'),
    );
    expect(screen.getByText(SETTINGS_MESSAGES.importingCsv)).toBeInTheDocument();

    pendingImport.resolve(true);
    await waitFor(() => expect(onImport).toHaveBeenCalledTimes(1));
    expect(
      screen.getByRole('button', { name: SETTINGS_MESSAGES.importCsv }),
    ).toBeEnabled();
    expect(onExport).not.toHaveBeenCalled();
  });

  it('CsvTransferButtons does not call callbacks when a dialog is cancelled', async () => {
    dialogMocks.save.mockResolvedValue(null);
    dialogMocks.open.mockResolvedValue(null);
    const onImport = vi.fn();
    const onExport = vi.fn();
    render(
      <CsvTransferButtons
        defaultExportFileName="employee_mappings.csv"
        onExport={onExport}
        onImport={onImport}
      />,
    );

    await userEvent.click(
      screen.getByRole('button', { name: SETTINGS_MESSAGES.exportCsv }),
    );
    await waitFor(() => expect(dialogMocks.save).toHaveBeenCalled());
    await userEvent.click(
      screen.getByRole('button', { name: SETTINGS_MESSAGES.importCsv }),
    );
    await waitFor(() => expect(dialogMocks.open).toHaveBeenCalled());
    expect(onExport).not.toHaveBeenCalled();
    expect(onImport).not.toHaveBeenCalled();
  });
});
