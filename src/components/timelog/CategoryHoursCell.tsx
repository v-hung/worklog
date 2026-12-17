export interface CategoryHoursCellProps {
  hours: number;
  emphasize?: boolean;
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

export function CategoryHoursCell({
  hours,
  emphasize = false,
}: CategoryHoursCellProps) {
  return (
    <span
      className={
        emphasize
          ? 'font-semibold tabular-nums text-foreground'
          : 'tabular-nums text-foreground/90'
      }
    >
      {formatHours(hours)}
    </span>
  );
}
