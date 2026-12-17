export interface CategoryHoursCellProps {
  hours: number;
}

function formatHours(hours: number): string {
  if (!Number.isFinite(hours)) {
    return String(hours);
  }
  if (Number.isInteger(hours)) {
    return String(hours);
  }
  return hours.toFixed(2).replace(/0+$/, '').replace(/\.$/, '');
}

export function CategoryHoursCell({ hours }: CategoryHoursCellProps) {
  return <span className="tabular-nums">{formatHours(hours)}</span>;
}
