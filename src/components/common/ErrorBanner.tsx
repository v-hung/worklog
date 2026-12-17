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
    <div className="error-banner" role="alert">
      <div className="error-banner-body">
        <strong className="error-banner-title">{title}</strong>
        <p className="error-banner-message">{message}</p>
        {detailsText ? <pre className="error-banner-details">{detailsText}</pre> : null}
      </div>
      {onDismiss ? (
        <Button variant="ghost" onClick={onDismiss} aria-label={UI_MESSAGES.dismiss}>
          {UI_MESSAGES.close}
        </Button>
      ) : null}
    </div>
  );
}
