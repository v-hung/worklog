import { AlertCircle, X } from 'lucide-react';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { UI_MESSAGES } from '@/constants/ui';
import { Button } from './Button';

export interface ErrorBannerProps {
  message: string;
  title?: string;
  details?: unknown;
  onDismiss?: () => void;
}

function formatDetails(details: unknown): string | null {
  if (details === undefined || details === null) {
    return null;
  }
  if (typeof details === 'string') {
    return details;
  }
  try {
    return JSON.stringify(details, null, 2);
  } catch {
    return String(details);
  }
}

export function ErrorBanner({
  message,
  title = UI_MESSAGES.errorTitle,
  details,
  onDismiss,
}: ErrorBannerProps) {
  const detailsText = formatDetails(details);
  return (
    <Alert variant="destructive" className="grid-cols-[1fr_auto] bg-destructive/5">
      <div className="flex min-w-0 items-start gap-2">
        <AlertCircle className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
        <div className="flex min-w-0 flex-col gap-1">
          <AlertTitle>{title}</AlertTitle>
          <AlertDescription>
            <p>{message}</p>
            {detailsText ? (
              <pre className="mt-2 max-h-40 w-full overflow-auto rounded-md bg-muted/60 p-2 font-mono text-xs whitespace-pre-wrap">
                {detailsText}
              </pre>
            ) : null}
          </AlertDescription>
        </div>
      </div>
      {onDismiss ? (
        <Button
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
