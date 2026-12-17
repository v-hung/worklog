import type { ReactNode } from 'react';
import { Card, CardContent } from '@/components/ui/card';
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
    <Card className="border-dashed py-10 text-center" role="status">
      <CardContent className="flex flex-col items-center gap-2">
        <p className="font-semibold">{title}</p>
        {description ? (
          <p className="text-sm text-muted-foreground">{description}</p>
        ) : null}
        {action ? <div className="mt-2">{action}</div> : null}
      </CardContent>
    </Card>
  );
}
