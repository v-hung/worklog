import { Trash2 } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { TIMELOG_MESSAGES } from '@/constants/timelog';
import { cn } from '@/lib/utils';

export interface PersonnelTabProps {
  user: string;
  active: boolean;
  tabId: string;
  panelId: string;
  disabled?: boolean;
  tabRef?: (element: HTMLButtonElement | null) => void;
  onSelect: () => void;
  onDelete: () => void;
}

export function PersonnelTab({
  user,
  active,
  tabId,
  panelId,
  disabled = false,
  tabRef,
  onSelect,
  onDelete,
}: PersonnelTabProps) {
  return (
    <div
      className={cn(
        'flex items-center gap-1 rounded-lg border bg-card p-1 shadow-xs transition-colors',
        active && 'border-primary/60 bg-accent/70 ring-1 ring-primary/20',
      )}
    >
      <button
        ref={tabRef}
        id={tabId}
        type="button"
        role="tab"
        aria-selected={active}
        aria-controls={panelId}
        tabIndex={active ? 0 : -1}
        disabled={disabled}
        onClick={onSelect}
        className={cn(
          'max-w-48 truncate rounded-md px-2.5 py-1.5 text-sm font-medium transition-colors outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50 disabled:pointer-events-none disabled:opacity-50',
          active
            ? 'font-semibold text-primary'
            : 'text-foreground hover:bg-muted hover:text-primary',
        )}
      >
        {user}
      </button>
      <Button
        type="button"
        variant="ghost"
        size="icon-xs"
        aria-label={TIMELOG_MESSAGES.deleteUserLabel(user)}
        title={TIMELOG_MESSAGES.deleteUserLabel(user)}
        disabled={disabled}
        onClick={(event) => {
          event.stopPropagation();
          onDelete();
        }}
        className="text-muted-foreground hover:bg-destructive/10 hover:text-destructive"
      >
        <Trash2 aria-hidden="true" />
      </Button>
    </div>
  );
}
