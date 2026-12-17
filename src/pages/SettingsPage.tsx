import { useEffect } from 'react';
import { Outlet, useBlocker } from 'react-router-dom';
import { ConfirmDialog } from '@/components/common/ConfirmDialog';
import { SettingsSidebar } from '@/components/settings/SettingsSidebar';
import type { SettingsOutletContext } from '@/components/settings/settings-context';
import { SETTINGS_MESSAGES } from '@/constants/settings';
import { useEmployeeMappings } from '@/hooks/useEmployeeMappings';
import { useHolidays } from '@/hooks/useHolidays';

export default function SettingsPage() {
  const mapping = useEmployeeMappings();
  const holidays = useHolidays();
  const { loadMappings } = mapping;
  const { loadHolidays } = holidays;

  useEffect(() => {
    void loadMappings();
    void loadHolidays();
  }, [loadMappings, loadHolidays]);

  const hasUnsavedChanges = mapping.dirty || holidays.dirty;
  const blocker = useBlocker(
    ({ currentLocation, nextLocation }) =>
      hasUnsavedChanges &&
      currentLocation.pathname !== nextLocation.pathname &&
      !nextLocation.pathname.startsWith('/settings'),
  );

  const context: SettingsOutletContext = { mapping, holidays };

  return (
    <section className="page-section" aria-labelledby="settings-page-title">
      <header className="page-header">
        <h2 id="settings-page-title" className="page-title">
          {SETTINGS_MESSAGES.pageTitle}
        </h2>
      </header>
      <div className="flex flex-col gap-4 md:flex-row md:items-start md:gap-6">
        <SettingsSidebar />
        <div className="min-w-0 flex-1">
          <Outlet context={context} />
        </div>
      </div>

      <ConfirmDialog
        open={blocker.state === 'blocked'}
        title={SETTINGS_MESSAGES.leaveTitle}
        message={SETTINGS_MESSAGES.leaveMessage}
        confirmLabel={SETTINGS_MESSAGES.leaveConfirm}
        cancelLabel={SETTINGS_MESSAGES.leaveCancel}
        onConfirm={() => blocker.proceed?.()}
        onCancel={() => blocker.reset?.()}
      />
    </section>
  );
}
