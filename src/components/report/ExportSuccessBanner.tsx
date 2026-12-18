import { CheckCircle2, X } from 'lucide-react';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { UI_MESSAGES } from '@/constants/ui';

export interface ExportSuccessBannerProps {
  outputPath: string;
  onDismiss?: () => void;
  onOpen?: () => void;
}

export function ExportSuccessBanner({
  outputPath,
  onDismiss,
  onOpen,
}: ExportSuccessBannerProps) {
  return (
    <Alert className="grid-cols-[1fr_auto] border-success-foreground/30 bg-success text-success-foreground">
      <div className="flex min-w-0 items-start gap-2">
        <CheckCircle2 className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
        <div className="flex min-w-0 flex-col gap-1">
          <AlertTitle>{UI_MESSAGES.exportSuccessTitle}</AlertTitle>
          <AlertDescription className="text-success-foreground">
            <p>{UI_MESSAGES.exportSuccessMessage}</p>
            {onOpen ? (
              <button
                type="button"
                onClick={onOpen}
                title={UI_MESSAGES.openExportedFile}
                className="cursor-pointer break-all text-left font-mono text-xs underline underline-offset-2 hover:opacity-80 focus-visible:outline-2 focus-visible:outline-offset-2"
                data-testid="export-success-path"
              >
                {outputPath}
              </button>
            ) : (
              <p className="break-all font-mono text-xs" data-testid="export-success-path">
                {outputPath}
              </p>
            )}
          </AlertDescription>
        </div>
      </div>
      {onDismiss ? (
        <Button
          type="button"
          variant="ghost"
          size="sm"
          onClick={onDismiss}
          aria-label={UI_MESSAGES.dismiss}
        >
          <X aria-hidden="true" />
          {UI_MESSAGES.dismiss}
        </Button>
      ) : null}
    </Alert>
  );
}
