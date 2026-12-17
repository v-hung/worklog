import type { ReactNode } from 'react';
import { Inbox } from 'lucide-react';
import { Card, CardContent } from '@/components/ui/card';
import { UI_MESSAGES } from '@/constants/ui';

export interface EmptyStateProps {
  title?: string;
  description?: string;
  action?: ReactNode;
  icon?: ReactNode;
}

export function EmptyState({
  title = UI_MESSAGES.noDataTitle,
  description = UI_MESSAGES.noDataDescription,
  action,
  icon,
}: EmptyStateProps) {
  return (
    <Card className="border-dashed bg-card/70 py-8 text-center" role="status">
      <CardContent className="flex flex-col items-center gap-2.5">
        <span className="flex size-10 items-center justify-center rounded-full bg-muted text-muted-foreground">
          {icon ?? <Inbox className="size-5" aria-hidden="true" />}
        </span>
        <p className="font-semibold">{title}</p>
        {description ? (
          <p className="max-w-xl text-sm text-muted-foreground">{description}</p>
        ) : null}
        {action ? <div className="mt-2">{action}</div> : null}
      </CardContent>
    </Card>
  );
}
