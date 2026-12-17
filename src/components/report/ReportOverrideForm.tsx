import { FolderOpen, FileSpreadsheet } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { UI_MESSAGES } from '@/constants/ui';
import type { MonthlyReportConfig_Deserialize } from '@/models/generated/bindings';

export interface ReportOverrideFormProps {
  config: MonthlyReportConfig_Deserialize;
  disabled?: boolean;
  onChooseOutputDir: () => void;
  onChooseTemplate: () => void;
  onChange: (patch: Partial<MonthlyReportConfig_Deserialize>) => void;
}

export function ReportOverrideForm({
  config,
  disabled = false,
  onChooseOutputDir,
  onChooseTemplate,
  onChange,
}: ReportOverrideFormProps) {
  return (
    <Card>
      <CardHeader>
        <CardTitle>{UI_MESSAGES.reportOverridesTitle}</CardTitle>
      </CardHeader>
      <CardContent className="grid gap-4 md:grid-cols-2">
        <div className="flex flex-col gap-1.5">
          <Label htmlFor="report-period-start">
            {UI_MESSAGES.reportPeriodStartLabel}
          </Label>
          <Input
            id="report-period-start"
            type="date"
            value={config.periodStart}
            disabled={disabled}
            onChange={(event) =>
              onChange({ periodStart: event.target.value })
            }
          />
        </div>
        <div className="flex flex-col gap-1.5">
          <Label htmlFor="report-period-end">
            {UI_MESSAGES.reportPeriodEndLabel}
          </Label>
          <Input
            id="report-period-end"
            type="date"
            value={config.periodEnd}
            disabled={disabled}
            onChange={(event) => onChange({ periodEnd: event.target.value })}
          />
        </div>
        <div className="flex flex-col gap-1.5">
          <Label htmlFor="report-standard-days">
            {UI_MESSAGES.reportStandardDaysLabel}
          </Label>
          <Input
            id="report-standard-days"
            type="number"
            min={1}
            value={config.standardDays}
            disabled={disabled}
            onChange={(event) =>
              onChange({
                standardDays:
                  event.target.value === ''
                    ? 0
                    : Number(event.target.value),
              })
            }
          />
        </div>
        <div className="flex flex-col gap-1.5">
          <Label htmlFor="report-standard-hours">
            {UI_MESSAGES.reportStandardDailyHoursLabel}
          </Label>
          <Input
            id="report-standard-hours"
            type="number"
            min={0}
            step="0.25"
            value={config.standardDailyHours}
            disabled={disabled}
            onChange={(event) =>
              onChange({
                standardDailyHours:
                  event.target.value === ''
                    ? 0
                    : Number(event.target.value),
              })
            }
          />
        </div>
        <div className="flex flex-col gap-1.5 md:col-span-2">
          <Label htmlFor="report-output-dir">
            {UI_MESSAGES.reportOutputDirLabel}
          </Label>
          <div className="flex gap-2">
            <Input
              id="report-output-dir"
              value={config.outputDir}
              disabled={disabled}
              onChange={(event) => onChange({ outputDir: event.target.value })}
            />
            <Button
              type="button"
              variant="outline"
              onClick={onChooseOutputDir}
              disabled={disabled}
            >
              <FolderOpen />
              {UI_MESSAGES.chooseOutputDir}
            </Button>
          </div>
        </div>
        <div className="flex flex-col gap-1.5 md:col-span-2">
          <Label htmlFor="report-template-path">
            {UI_MESSAGES.reportTemplateLabel}
          </Label>
          <div className="flex gap-2">
            <Input
              id="report-template-path"
              value={config.templatePath ?? ''}
              disabled={disabled}
              onChange={(event) =>
                onChange({ templatePath: event.target.value || null })
              }
            />
            <Button
              type="button"
              variant="outline"
              onClick={onChooseTemplate}
              disabled={disabled}
            >
              <FileSpreadsheet />
              {UI_MESSAGES.chooseTemplate}
            </Button>
          </div>
        </div>
      </CardContent>
    </Card>
  );
}
