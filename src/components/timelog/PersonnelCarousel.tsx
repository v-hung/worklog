import { useEffect, useMemo, useRef, useState } from 'react';
import type { KeyboardEvent } from 'react';
import { ChevronLeft, ChevronRight, Users } from 'lucide-react';
import { ConfirmDialog } from '@/components/common/ConfirmDialog';
import { EmptyState } from '@/components/common/EmptyState';
import { Button } from '@/components/ui/button';
import { TIMELOG_MESSAGES } from '@/constants/timelog';
import type { DailyUserSummary } from '@/models/generated/bindings';
import { PersonnelTab } from './PersonnelTab';

export interface PersonnelCarouselProps {
  summaries: DailyUserSummary[];
  selectedUser: string | null;
  onSelectUser: (user: string) => void;
  onRemoveUser: (user: string) => Promise<void> | void;
  disabled?: boolean;
}

export function PersonnelCarousel({
  summaries,
  selectedUser,
  onSelectUser,
  onRemoveUser,
  disabled = false,
}: PersonnelCarouselProps) {
  const users = useMemo(() => {
    const seen = new Set<string>();
    const list: string[] = [];
    for (const summary of summaries) {
      if (!seen.has(summary.user)) {
        seen.add(summary.user);
        list.push(summary.user);
      }
    }
    return list;
  }, [summaries]);

  const [pendingRemoval, setPendingRemoval] = useState<string | null>(null);
  const [removing, setRemoving] = useState(false);
  const tabRefs = useRef<Record<string, HTMLButtonElement | null>>({});
  const scrollRef = useRef<HTMLDivElement | null>(null);

  const scrollList = (direction: 1 | -1) => {
    const container = scrollRef.current;
    if (!container) {
      return;
    }
    container.scrollBy({
      left: direction * container.clientWidth * 0.8,
      behavior: 'smooth',
    });
  };

  useEffect(() => {
    if (!selectedUser) {
      return;
    }
    const element = tabRefs.current[selectedUser];
    if (element && typeof element.scrollIntoView === 'function') {
      element.scrollIntoView({ inline: 'nearest', block: 'nearest' });
    }
  }, [selectedUser]);

  const handleKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (users.length === 0) {
      return;
    }
    const currentIndex = Math.max(
      0,
      selectedUser ? users.indexOf(selectedUser) : 0,
    );
    let nextIndex: number | null = null;
    switch (event.key) {
      case 'ArrowRight':
        nextIndex = (currentIndex + 1) % users.length;
        break;
      case 'ArrowLeft':
        nextIndex = (currentIndex - 1 + users.length) % users.length;
        break;
      case 'Home':
        nextIndex = 0;
        break;
      case 'End':
        nextIndex = users.length - 1;
        break;
      default:
        break;
    }
    if (nextIndex === null) {
      return;
    }
    event.preventDefault();
    const nextUser = users[nextIndex];
    onSelectUser(nextUser);
    tabRefs.current[nextUser]?.focus();
  };

  const handleConfirmRemoval = () => {
    const target = pendingRemoval;
    if (!target) {
      return;
    }
    setRemoving(true);
    void Promise.resolve(onRemoveUser(target)).finally(() => {
      setRemoving(false);
      setPendingRemoval(null);
    });
  };

  if (users.length === 0) {
    return (
      <section
        className="flex flex-col gap-2"
        aria-label={TIMELOG_MESSAGES.personnelCarouselLabel}
      >
        <h3 className="section-title">{TIMELOG_MESSAGES.personnelTabsLabel}</h3>
        <EmptyState
          title={TIMELOG_MESSAGES.personnelTabsLabel}
          description={TIMELOG_MESSAGES.personnelEmpty}
          icon={<Users className="size-5" aria-hidden="true" />}
        />
      </section>
    );
  }

  return (
    <section
      className="surface-card flex flex-col gap-3"
      aria-label={TIMELOG_MESSAGES.personnelCarouselLabel}
    >
      <div className="flex flex-wrap items-center justify-between gap-2">
        <h3 className="section-title flex items-center gap-2">
          <Users className="size-4 text-muted-foreground" aria-hidden="true" />
          {TIMELOG_MESSAGES.personnelTabsLabel}
        </h3>
        <span className="text-xs text-muted-foreground">
          {TIMELOG_MESSAGES.personnelCount(users.length)}
        </span>
      </div>
      <div
        className="flex items-center gap-2"
        role="region"
        aria-roledescription="carousel"
        aria-label={TIMELOG_MESSAGES.personnelCarouselLabel}
      >
        <Button
          type="button"
          variant="outline"
          size="icon-sm"
          className="shrink-0"
          aria-label={TIMELOG_MESSAGES.personnelPrevious}
          onClick={() => scrollList(-1)}
        >
          <ChevronLeft aria-hidden="true" />
        </Button>
        <div
          ref={scrollRef}
          className="min-w-0 flex-1 overflow-x-auto py-1"
        >
          <div
            role="tablist"
            aria-label={TIMELOG_MESSAGES.personnelTabsLabel}
            className="flex w-max gap-2 px-0.5"
            onKeyDown={handleKeyDown}
          >
            {users.map((user, index) => {
              const active = selectedUser === user;
              return (
                <PersonnelTab
                  key={user}
                  user={user}
                  active={active}
                  tabId={`personnel-tab-${index}`}
                  panelId="personnel-summary-panel"
                  disabled={disabled}
                  tabRef={(element) => {
                    tabRefs.current[user] = element;
                  }}
                  onSelect={() => onSelectUser(user)}
                  onDelete={() => setPendingRemoval(user)}
                />
              );
            })}
          </div>
        </div>
        <Button
          type="button"
          variant="outline"
          size="icon-sm"
          className="shrink-0"
          aria-label={TIMELOG_MESSAGES.personnelNext}
          onClick={() => scrollList(1)}
        >
          <ChevronRight aria-hidden="true" />
        </Button>
      </div>

      <ConfirmDialog
        open={pendingRemoval !== null}
        modal={false}
        title={TIMELOG_MESSAGES.deleteUserTitle}
        message={
          pendingRemoval
            ? TIMELOG_MESSAGES.deleteUserMessage(pendingRemoval)
            : ''
        }
        confirmLabel={TIMELOG_MESSAGES.deleteUserConfirm}
        confirming={removing}
        onConfirm={handleConfirmRemoval}
        onCancel={() => {
          if (!removing) {
            setPendingRemoval(null);
          }
        }}
      />
    </section>
  );
}
