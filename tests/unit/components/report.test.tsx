import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import { UI_MESSAGES, WARNING_MESSAGES } from '@/constants/ui';
import type { ExportResult } from '@/models/generated/bindings';

import { ExportResultPanel } from '@/components/report/ExportResultPanel';

const exportResult: ExportResult = {
  outputPath: 'C:/output/実績稼働時間管理表_製造第二課-20261214-20261218(1).xlsx',
  fileName: '実績稼働時間管理表_製造第二課-20261214-20261218(1).xlsx',
  sheetNames: ['実績稼働時間', '集計_Dashboard', 'TimeSheet_HungNV'],
  employeesExported: 1,
  recalculatedCells: 12,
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
};

describe('ExportResultPanel (integrated Timelog export result)', () => {
  it('shows file name, output path, sheets, counts and warning codes/messages', () => {
    render(<ExportResultPanel result={exportResult} />);

    expect(screen.getByText(exportResult.fileName)).toBeInTheDocument();
    expect(screen.getByText(exportResult.outputPath)).toBeInTheDocument();
    for (const sheetName of exportResult.sheetNames) {
      expect(screen.getByText(sheetName)).toBeInTheDocument();
    }
    expect(screen.getByText('UNMAPPED_EMPLOYEE')).toBeInTheDocument();
    expect(screen.getByText('SHORT_NAME_COLLISION')).toBeInTheDocument();
    expect(
      screen.getByText(WARNING_MESSAGES.UNMAPPED_EMPLOYEE),
    ).toBeInTheDocument();
    expect(
      screen.getByText(
        'Tên viết tắt bị trùng; đã dùng tên tạm kèm hậu tố.',
      ),
    ).toBeInTheDocument();

    const warningTable = screen.getByRole('table');
    expect(warningTable).toBeInTheDocument();
    expect(screen.getByText(UI_MESSAGES.exportResultTitle)).toBeInTheDocument();
    expect(
      screen.getAllByText(UI_MESSAGES.exportWarnings).length,
    ).toBeGreaterThan(0);
  });

  it('shows an explicit no-warnings state when there are no export warnings', () => {
    render(
      <ExportResultPanel
        result={{ ...exportResult, warnings: [], recalculatedCells: 0 }}
      />,
    );

    expect(screen.getByText(UI_MESSAGES.exportNoWarnings)).toBeInTheDocument();
    expect(screen.queryByRole('table')).not.toBeInTheDocument();
    expect(screen.getByText(exportResult.fileName)).toBeInTheDocument();
  });
});
