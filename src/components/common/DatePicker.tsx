import { useState } from 'react';
import { format, isValid, parse } from 'date-fns';
import { vi } from 'date-fns/locale';
import { CalendarDays } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Calendar } from '@/components/ui/calendar';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { UI_MESSAGES } from '@/constants/ui';
import { cn } from '@/lib/utils';

export const ISO_DATE_FORMAT = 'yyyy-MM-dd';
const DISPLAY_DATE_FORMAT = 'dd/MM/yyyy';

export function parseIsoDate(value: string): Date | undefined {
  if (!value) {
    return undefined;
  }
  const parsed = parse(value, ISO_DATE_FORMAT, new Date());
  return isValid(parsed) ? parsed : undefined;
}

export interface DatePickerProps {
  id: string;
  value: string;
  onChange: (value: string) => void;
  disabled?: boolean;
  invalid?: boolean;
  placeholder?: string;
  'aria-describedby'?: string;
}

export function DatePicker({
  id,
  value,
  onChange,
  disabled = false,
  invalid = false,
  placeholder = UI_MESSAGES.datePlaceholder,
  'aria-describedby': ariaDescribedBy,
}: DatePickerProps) {
  const [open, setOpen] = useState(false);
  const selected = parseIsoDate(value);

  return (
    <Popover open={open} onOpenChange={setOpen}>
      <PopoverTrigger asChild>
        <Button
          id={id}
          type="button"
          variant="outline"
          disabled={disabled}
          aria-invalid={invalid ? 'true' : undefined}
          aria-describedby={ariaDescribedBy || undefined}
          className={cn(
            'w-full justify-start font-normal',
            !selected && 'text-muted-foreground',
            invalid && 'border-destructive',
          )}
        >
          <CalendarDays aria-hidden="true" />
          {selected ? format(selected, DISPLAY_DATE_FORMAT) : placeholder}
        </Button>
      </PopoverTrigger>
      <PopoverContent align="start" className="w-auto p-0">
        <Calendar
          mode="single"
          selected={selected}
          defaultMonth={selected}
          locale={vi}
          onSelect={(date) => {
            if (date) {
              onChange(format(date, ISO_DATE_FORMAT));
              setOpen(false);
            }
          }}
        />
      </PopoverContent>
    </Popover>
  );
}
