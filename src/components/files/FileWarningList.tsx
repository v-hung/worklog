import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { UI_MESSAGES } from '@/constants/ui';
import type { RowWarning } from '@/models/generated/bindings';

export interface FileWarningListProps {
  warnings: RowWarning[];
}

export function FileWarningList({ warnings }: FileWarningListProps) {
  if (warnings.length === 0) {
    return null;
  }

  return (
    <section
      className="flex flex-col gap-2"
      aria-label={UI_MESSAGES.warningsTitle}
    >
      <h3 className="section-title">{UI_MESSAGES.warningsTitle}</h3>
      <ul className="flex flex-col gap-2">
        {warnings.map((warning, index) => (
          <li
            key={`${warning.fileId ?? warning.fileName}-${warning.line}-${warning.code}-${index}`}
          >
            <Alert className="border-warning bg-warning text-warning-foreground">
              <AlertTitle className="text-sm">
                {warning.fileName} • Dòng {warning.line}
                {warning.field ? ` • Cột ${warning.field}` : ''}
              </AlertTitle>
              <AlertDescription className="text-warning-foreground">
                <p>{warning.message}</p>
                <p className="text-xs opacity-80">{warning.code}</p>
              </AlertDescription>
            </Alert>
          </li>
        ))}
      </ul>
    </section>
  );
}
