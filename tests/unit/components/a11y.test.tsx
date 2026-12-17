import { fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { useState } from 'react';
import { describe, expect, it, vi } from 'vitest';
import { ConfirmDialog } from '@/components/common/ConfirmDialog';
import { EmptyState } from '@/components/common/EmptyState';
import { ErrorBanner } from '@/components/common/ErrorBanner';
import { FileWarningList } from '@/components/files/FileWarningList';
import { ImportedFileList } from '@/components/files/ImportedFileList';
import { InlineMappingTable } from '@/components/settings/InlineMappingTable';
import { TIMELOG_MESSAGES } from '@/constants/timelog';
import { UI_MESSAGES } from '@/constants/ui';
import type { EmployeeMapping, FileEntry } from '@/models/generated/bindings';

const mappings: EmployeeMapping[] = [
  { shortName: 'HungNV', fullName: 'Nguyen Viet Hung', role: 'SE' },
  { shortName: 'AnhQTV', fullName: 'Tran Quoc Anh', role: '' },
];

function ConfirmHarness({
  onConfirm,
  onCancel,
}: {
  onConfirm: () => void;
  onCancel: () => void;
}) {
  const [open, setOpen] = useState(true);
  return (
    <>
      <button type="button" onClick={() => setOpen(true)}>
        Mở dialog
      </button>
      <ConfirmDialog
        open={open}
        title="Xóa dữ liệu"
        message="Bạn có chắc không?"
        confirmLabel="Xóa"
        onConfirm={() => {
          onConfirm();
          setOpen(false);
        }}
        onCancel={() => {
          onCancel();
          setOpen(false);
        }}
      />
    </>
  );
}

describe('accessibility and UI states', () => {
  it('ConfirmDialog supports Escape to cancel and Enter to confirm', async () => {
    const onConfirm = vi.fn();
    const onCancel = vi.fn();
    render(<ConfirmHarness onConfirm={onConfirm} onCancel={onCancel} />);

    let dialog = await screen.findByRole('dialog');
    expect(dialog).toHaveTextContent('Bạn có chắc không?');
    await userEvent.keyboard('{Escape}');
    await waitFor(() => expect(onCancel).toHaveBeenCalledTimes(1));
    expect(onConfirm).not.toHaveBeenCalled();
    await waitFor(() =>
      expect(screen.queryByRole('dialog')).not.toBeInTheDocument(),
    );

    await userEvent.click(screen.getByRole('button', { name: 'Mở dialog' }));
    dialog = await screen.findByRole('dialog');
    fireEvent.keyDown(dialog, { key: 'Enter', code: 'Enter' });
    await waitFor(() => expect(onConfirm).toHaveBeenCalledTimes(1));
  });

  it('renders empty, error and warning states with both icon and text (not color-only)', () => {
    render(
      <div>
        <EmptyState title="Chưa có dữ liệu" description="Hãy nạp tệp CSV" />
        <ErrorBanner message="Không thể đọc tệp" onDismiss={() => {}} />
        <FileWarningList
          warnings={[
            {
              fileId: 'file-1',
              fileName: 'timelog.csv',
              line: 3,
              field: 'Hours',
              code: 'CSV_INVALID_HOURS',
              message: 'Giá trị giờ trong dòng không hợp lệ.',
            },
          ]}
        />
      </div>,
    );

    const emptyText = screen.getByText('Chưa có dữ liệu');
    const emptyState = emptyText.closest('[role="status"]');
    expect(emptyState).not.toBeNull();
    expect(emptyState!.querySelector('svg')).not.toBeNull();

    const alerts = screen.getAllByRole('alert');
    expect(alerts.length).toBeGreaterThanOrEqual(2);
    for (const alert of alerts) {
      expect((alert.textContent ?? '').trim().length).toBeGreaterThan(0);
      expect(alert.querySelector('svg')).not.toBeNull();
    }

    const dismissButton = screen.getByRole('button', {
      name: UI_MESSAGES.dismiss,
    });
    expect(dismissButton.className).toMatch(/focus-visible:ring/);
  });

  it('InlineMappingTable supports Tab/Enter/Escape keyboard flows and exposes field error ARIA wiring', async () => {
    const onAdd = vi.fn();
    const onUpdate = vi.fn();
    const onRemove = vi.fn();
    const user = userEvent.setup();
    render(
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

    const addButton = screen.getByRole('button', {
      name: /Thêm dòng mapping/i,
    });
    addButton.focus();
    await user.keyboard('{Enter}');
    expect(onAdd).toHaveBeenCalledTimes(1);

    const shortInput = screen.getAllByLabelText(
      new RegExp(UI_MESSAGES.employeeShortName),
    )[0];
    expect(shortInput).toHaveAttribute('aria-invalid', 'true');
    const describedBy = shortInput.getAttribute('aria-describedby');
    expect(describedBy).toBeTruthy();
    expect(document.getElementById(describedBy!)).toHaveAttribute('role', 'alert');

    shortInput.focus();
    await user.tab();
    expect(document.activeElement).not.toBe(shortInput);
    expect(document.activeElement).toHaveAccessibleName();

    const deleteButton = screen.getByRole('button', { name: /Xóa HungNV/ });
    expect(deleteButton.className).toMatch(/focus-visible:ring/);
    deleteButton.focus();
    await user.keyboard('{Enter}');
    const dialog = await screen.findByRole('dialog');
    expect(within(dialog).getByText(/HungNV/)).toBeInTheDocument();
    await user.keyboard('{Escape}');
    await waitFor(() =>
      expect(screen.queryByRole('dialog')).not.toBeInTheDocument(),
    );
    expect(onRemove).not.toHaveBeenCalled();
  });

  it('keeps many imported files in a bounded scroll container with accessible delete buttons', () => {
    const files: FileEntry[] = Array.from({ length: 40 }, (_, index) => ({
      id: `file-${index}`,
      fileName: `timelog_${index}.csv`,
      path: `C:/data/timelog_${index}.csv`,
      loadedOrder: index,
      rowCount: 10,
      validRowCount: 10,
      warningCount: 0,
      status: 'OK',
    }));
    render(
      <ImportedFileList
        files={files}
        onRemove={vi.fn()}
        onRequestClearAll={vi.fn()}
      />,
    );

    const list = screen.getByRole('list');
    expect(list.className).toMatch(/overflow-x-auto/);
    expect(list).toHaveAttribute('tabindex', '0');
    expect(list).toHaveAccessibleName(TIMELOG_MESSAGES.fileListScrollLabel);
    expect(
      screen.getByRole('button', { name: UI_MESSAGES.clearFilesAll }),
    ).toBeInTheDocument();
    for (const file of files) {
      expect(
        screen.getByRole('button', { name: `Xóa ${file.fileName}` }),
      ).toBeInTheDocument();
    }
  });
});
