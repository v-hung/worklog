import { fireEvent, render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import { UI_MESSAGES } from '@/constants/ui';

import { ExportSuccessBanner } from '@/components/report/ExportSuccessBanner';

const outputPath = 'C:/output/実績稼働時間管理表_製造第二課-20261214-20261218.xlsx';

describe('ExportSuccessBanner (export notification at top of Timelog)', () => {
  it('shows success title and the saved output path', () => {
    render(<ExportSuccessBanner outputPath={outputPath} />);

    expect(screen.getByText(UI_MESSAGES.exportSuccessTitle)).toBeInTheDocument();
    expect(screen.getByText(UI_MESSAGES.exportSuccessMessage)).toBeInTheDocument();
    expect(screen.getByTestId('export-success-path')).toHaveTextContent(outputPath);
    expect(screen.getByRole('alert')).toBeInTheDocument();
  });

  it('calls onDismiss when the dismiss button is pressed', () => {
    const onDismiss = vi.fn();
    render(<ExportSuccessBanner outputPath={outputPath} onDismiss={onDismiss} />);

    fireEvent.click(screen.getByRole('button', { name: UI_MESSAGES.dismiss }));

    expect(onDismiss).toHaveBeenCalledTimes(1);
  });

  it('calls onOpen when the saved path is clicked', () => {
    const onOpen = vi.fn();
    render(<ExportSuccessBanner outputPath={outputPath} onOpen={onOpen} />);

    fireEvent.click(screen.getByTestId('export-success-path'));

    expect(onOpen).toHaveBeenCalledTimes(1);
  });
});
