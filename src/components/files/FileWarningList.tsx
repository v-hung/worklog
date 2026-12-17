import { AlertTriangle } from 'lucide-react';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { TIMELOG_MESSAGES } from '@/constants/timelog';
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
      <h3 className="section-title flex items-center gap-2">
        <AlertTriangle
          className="size-4 text-warning-foreground"
          aria-hidden="true"
        />
        {UI_MESSAGES.warningsTitle}
      </h3>
      <ul className="flex max-h-72 flex-col gap-2 overflow-y-auto pr-1">
        {warnings.map((warning, index) => (
          <li
            key={`${warning.fileId ?? warning.fileName}-${warning.line}-${warning.code}-${index}`}
          >
            <Alert className="border-warning bg-warning text-warning-foreground">
              <AlertTriangle aria-hidden="true" />
              <AlertTitle className="text-sm">
                {warning.fileName} •{' '}
                {TIMELOG_MESSAGES.warningLineColumn(
                  warning.line,
                  warning.field ?? undefined,
                )}
              </AlertTitle>
              <AlertDescription className="text-warning-foreground">
                <p>{warning.message}</p>
                <p className="font-mono text-xs opacity-80">{warning.code}</p>
              </AlertDescription>
            </Alert>
          </li>
        ))}
      </ul>
    </section>
  );
}
