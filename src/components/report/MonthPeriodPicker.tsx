import { useEffect, useState } from 'react';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { UI_MESSAGES } from '@/constants/ui';

export interface MonthPeriodPickerProps {
  year: number;
  month: number;
  disabled?: boolean;
  onChange: (year: number, month: number) => void;
}

export function MonthPeriodPicker({
  year,
  month,
  disabled = false,
  onChange,
}: MonthPeriodPickerProps) {
  const [yearText, setYearText] = useState(String(year));
  const [monthText, setMonthText] = useState(String(month));

  useEffect(() => {
    setYearText(String(year));
  }, [year]);

  useEffect(() => {
    setMonthText(String(month));
  }, [month]);

  const handleYearChange = (value: string) => {
    setYearText(value);
    const parsed = Number(value);
    if (Number.isInteger(parsed) && parsed >= 2000 && parsed <= 9999) {
      onChange(parsed, month);
    }
  };

  const handleMonthChange = (value: string) => {
    setMonthText(value);
    const parsed = Number(value);
    if (Number.isInteger(parsed) && parsed >= 1 && parsed <= 12) {
      onChange(year, parsed);
    }
  };

  return (
    <Card>
      <CardHeader>
        <CardTitle>{UI_MESSAGES.reportMonthPeriodTitle}</CardTitle>
      </CardHeader>
      <CardContent className="flex flex-wrap items-end gap-4">
        <div className="flex flex-col gap-1.5">
          <Label htmlFor="report-year">{UI_MESSAGES.reportYearLabel}</Label>
          <Input
            id="report-year"
            type="number"
            min={2000}
            max={9999}
            value={yearText}
            disabled={disabled}
            onChange={(event) => handleYearChange(event.target.value)}
            className="w-28"
          />
        </div>
        <div className="flex flex-col gap-1.5">
          <Label htmlFor="report-month">{UI_MESSAGES.reportMonthLabel}</Label>
          <Input
            id="report-month"
            type="number"
            min={1}
            max={12}
            value={monthText}
            disabled={disabled}
            onChange={(event) => handleMonthChange(event.target.value)}
            className="w-24"
          />
        </div>
      </CardContent>
    </Card>
  );
}
