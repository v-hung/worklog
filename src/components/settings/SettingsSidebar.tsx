import { NavLink } from 'react-router-dom';
import { CalendarDays, Users } from 'lucide-react';
import { SETTINGS_MESSAGES } from '@/constants/settings';
import { SETTINGS_TABS } from '@/constants/routes';
import { cn } from '@/lib/utils';

const TAB_ICONS = {
  mapping: Users,
  holidays: CalendarDays,
} as const;

export function SettingsSidebar() {
  return (
    <nav
      className="flex flex-col gap-1 rounded-xl border bg-card p-2 shadow-xs md:w-56 md:shrink-0"
      aria-label={SETTINGS_MESSAGES.sidebarLabel}
    >
      {SETTINGS_TABS.map((tab) => {
        const Icon = TAB_ICONS[tab.id];
        return (
          <NavLink
            key={tab.id}
            to={tab.path}
            className={({ isActive }) =>
              cn(
                'flex items-center gap-2 rounded-lg px-3 py-2 text-sm font-medium transition-colors outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50',
                isActive
                  ? 'bg-primary text-primary-foreground shadow-xs'
                  : 'text-muted-foreground hover:bg-muted hover:text-foreground',
              )
            }
          >
            <Icon className="size-4" aria-hidden="true" />
            {tab.label}
          </NavLink>
        );
      })}
    </nav>
  );
}
