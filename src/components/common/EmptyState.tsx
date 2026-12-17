import type { ReactNode } from 'react';
import { UI_MESSAGES } from '@/constants/ui';

export interface EmptyStateProps {
  title?: string;
  description?: string;
  action?: ReactNode;
}

export function EmptyState({
  title = UI_MESSAGES.noDataTitle,
  description = UI_MESSAGES.noDataDescription,
  action,
}: EmptyStateProps) {
  return (
    <div className="empty-state" role="status">
      <p className="empty-state-title">{title}</p>
      {description ? <p className="empty-state-description">{description}</p> : null}
      {action ? <div className="empty-state-action">{action}</div> : null}
    </div>
  );
}
