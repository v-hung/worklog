import { useState, type FormEvent } from 'react';
import { Plus, X } from 'lucide-react';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { UI_MESSAGES } from '@/constants/ui';

export interface HolidayEditorProps {
  holidays: string[];
  disabled?: boolean;
  onChange: (holidays: string[]) => void;
}

function normalizeHolidays(holidays: string[]): string[] {
  return Array.from(new Set(holidays.map((day) => day.trim()).filter(Boolean))).sort();
}

export function HolidayEditor({
  holidays,
  disabled = false,
  onChange,
}: HolidayEditorProps) {
  const [newHoliday, setNewHoliday] = useState('');

  const handleAdd = (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const trimmed = newHoliday.trim();
    if (!trimmed) {
      return;
    }
    onChange(normalizeHolidays([...holidays, trimmed]));
    setNewHoliday('');
  };

  const handleRemove = (holiday: string) => {
    onChange(holidays.filter((day) => day !== holiday));
  };

  return (
    <Card>
      <CardHeader>
        <CardTitle>{UI_MESSAGES.holidaysTitle}</CardTitle>
      </CardHeader>
      <CardContent className="flex flex-col gap-3">
        <form className="flex flex-wrap items-end gap-2" onSubmit={handleAdd}>
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="holiday-date">
              {UI_MESSAGES.holidayDateLabel}
            </Label>
            <Input
              id="holiday-date"
              type="date"
              value={newHoliday}
              disabled={disabled}
              onChange={(event) => setNewHoliday(event.target.value)}
              className="w-48"
            />
          </div>
          <Button type="submit" variant="outline" disabled={disabled || !newHoliday}>
            <Plus />
            {UI_MESSAGES.addHoliday}
          </Button>
        </form>

        {holidays.length === 0 ? (
          <p className="text-sm text-muted-foreground">{UI_MESSAGES.noHolidays}</p>
        ) : (
          <ul className="flex flex-wrap gap-2" aria-label={UI_MESSAGES.holidaysTitle}>
            {holidays.map((holiday) => (
              <li key={holiday}>
                <Badge variant="secondary" className="gap-1">
                  {holiday}
                  <button
                    type="button"
                    className="ml-1 rounded-full p-0.5 hover:bg-muted"
                    aria-label={`${UI_MESSAGES.removeHoliday} ${holiday}`}
                    disabled={disabled}
                    onClick={() => handleRemove(holiday)}
                  >
                    <X className="size-3" />
                  </button>
                </Badge>
              </li>
            ))}
          </ul>
        )}
      </CardContent>
    </Card>
  );
}
