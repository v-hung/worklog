import type { UseEmployeeMappingsResult } from '@/hooks/useEmployeeMappings';
import type { UseHolidaysResult } from '@/hooks/useHolidays';

export interface SettingsOutletContext {
  mapping: UseEmployeeMappingsResult;
  holidays: UseHolidaysResult;
}
