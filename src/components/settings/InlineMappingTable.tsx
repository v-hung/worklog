import { useEffect, useState } from 'react';
import { AlertCircle, Plus, Trash2, Users } from 'lucide-react';
import { ConfirmDialog } from '@/components/common/ConfirmDialog';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@/components/ui/table';
import { SETTINGS_MESSAGES } from '@/constants/settings';
import { UI_MESSAGES } from '@/constants/ui';
import type { MappingFieldError } from '@/hooks/useEmployeeMappings';
import type { EmployeeMapping } from '@/models/generated/bindings';

export interface InlineMappingTableProps {
  mappings: EmployeeMapping[];
  fieldErrors?: MappingFieldError[];
  disabled?: boolean;
  onAdd: () => void;
  onUpdate: (index: number, mapping: EmployeeMapping) => void;
  onRemove: (index: number) => void;
}

interface CellErrorsProps {
  errors: MappingFieldError[];
  idPrefix: string;
}

function CellErrors({ errors, idPrefix }: CellErrorsProps) {
  if (errors.length === 0) {
    return null;
  }
  return (
    <div className="mt-1 flex flex-col gap-0.5">
      {errors.map((error, position) => (
        <p
          key={`${idPrefix}-${position}`}
          id={`${idPrefix}-${position}`}
          role="alert"
          className="mt-1 flex items-start gap-1 text-xs text-destructive"
        >
          <AlertCircle className="mt-0.5 size-3 shrink-0" aria-hidden="true" />
          <span>{error.reason}</span>
        </p>
      ))}
    </div>
  );
}

function errorIds(errors: MappingFieldError[], idPrefix: string): string | undefined {
  if (errors.length === 0) {
    return undefined;
  }
  return errors.map((_, position) => `${idPrefix}-${position}`).join(' ');
}

export function InlineMappingTable({
  mappings,
  fieldErrors = [],
  disabled = false,
  onAdd,
  onUpdate,
  onRemove,
}: InlineMappingTableProps) {
  const [drafts, setDrafts] = useState<EmployeeMapping[]>(mappings);
  const [pendingRemoveIndex, setPendingRemoveIndex] = useState<number | null>(
    null,
  );

  useEffect(() => {
    setDrafts(mappings);
  }, [mappings]);

  const updateField = (
    index: number,
    patch: Partial<EmployeeMapping>,
  ) => {
    const current = drafts[index];
    if (!current) {
      return;
    }
    const next = { ...current, ...patch };
    setDrafts((previous) =>
      previous.map((item, itemIndex) => (itemIndex === index ? next : item)),
    );
    onUpdate(index, next);
  };

  const pendingMapping =
    pendingRemoveIndex !== null ? mappings[pendingRemoveIndex] : undefined;
  const pendingLabel = pendingMapping
    ? pendingMapping.shortName.trim() ||
      SETTINGS_MESSAGES.rowNumber(pendingRemoveIndex ?? 0)
    : '';

  const handleConfirmRemove = () => {
    if (pendingRemoveIndex !== null) {
      onRemove(pendingRemoveIndex);
    }
    setPendingRemoveIndex(null);
  };

  return (
    <div className="flex flex-col gap-3">
      <div>
        <Button type="button" variant="outline" onClick={onAdd} disabled={disabled}>
          <Plus aria-hidden="true" />
          {SETTINGS_MESSAGES.addMappingRow}
        </Button>
      </div>

      {drafts.length === 0 ? (
        <div
          className="flex flex-col items-center gap-1.5 rounded-lg border border-dashed bg-muted/30 p-6 text-center"
          role="status"
        >
          <Users className="size-5 text-muted-foreground" aria-hidden="true" />
          <p className="font-medium">{SETTINGS_MESSAGES.mappingEmptyTitle}</p>
          <p className="text-sm text-muted-foreground">
            {SETTINGS_MESSAGES.mappingEmptyDescription}
          </p>
        </div>
      ) : (
        <div className="overflow-x-auto rounded-lg border bg-card shadow-xs">
          <Table aria-label={SETTINGS_MESSAGES.mappingTableLabel}>
            <TableHeader>
              <TableRow>
                <TableHead scope="col">{UI_MESSAGES.employeeTableIndex}</TableHead>
                <TableHead scope="col">{UI_MESSAGES.employeeShortName}</TableHead>
                <TableHead scope="col">{UI_MESSAGES.employeeFullName}</TableHead>
                <TableHead scope="col">{UI_MESSAGES.employeeRole}</TableHead>
                <TableHead scope="col">{UI_MESSAGES.employeeTableActions}</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {drafts.map((mapping, index) => {
                const sourceMapping = mappings[index] ?? mapping;
                const shortErrors = fieldErrors.filter(
                  (error) => error.index === index && error.field === 'shortName',
                );
                const fullErrors = fieldErrors.filter(
                  (error) => error.index === index && error.field === 'fullName',
                );
                const shortId = `mapping-short-name-${index}`;
                const fullId = `mapping-full-name-${index}`;
                const roleId = `mapping-role-${index}`;
                return (
                  <TableRow key={index}>
                    <TableCell>{index + 1}</TableCell>
                    <TableCell className="min-w-40">
                      <Label htmlFor={shortId} className="sr-only">
                        {`${UI_MESSAGES.employeeShortName} ${SETTINGS_MESSAGES.rowNumber(index)}`}
                      </Label>
                      <Input
                        id={shortId}
                        value={mapping.shortName}
                        placeholder={UI_MESSAGES.employeeShortNamePlaceholder}
                        disabled={disabled}
                        aria-invalid={shortErrors.length > 0 ? 'true' : undefined}
                        aria-describedby={errorIds(shortErrors, `${shortId}-error`)}
                        onChange={(event) =>
                          updateField(index, { shortName: event.target.value })
                        }
                      />
                      <CellErrors errors={shortErrors} idPrefix={`${shortId}-error`} />
                    </TableCell>
                    <TableCell className="min-w-48">
                      <Label htmlFor={fullId} className="sr-only">
                        {`${UI_MESSAGES.employeeFullName} ${SETTINGS_MESSAGES.rowNumber(index)}`}
                      </Label>
                      <Input
                        id={fullId}
                        value={mapping.fullName}
                        placeholder={UI_MESSAGES.employeeFullNamePlaceholder}
                        disabled={disabled}
                        aria-invalid={fullErrors.length > 0 ? 'true' : undefined}
                        aria-describedby={errorIds(fullErrors, `${fullId}-error`)}
                        onChange={(event) =>
                          updateField(index, { fullName: event.target.value })
                        }
                      />
                      <CellErrors errors={fullErrors} idPrefix={`${fullId}-error`} />
                    </TableCell>
                    <TableCell className="min-w-32">
                      <Label htmlFor={roleId} className="sr-only">
                        {`${UI_MESSAGES.employeeRole} ${SETTINGS_MESSAGES.rowNumber(index)}`}
                      </Label>
                      <Input
                        id={roleId}
                        value={mapping.role}
                        placeholder={UI_MESSAGES.employeeRolePlaceholder}
                        disabled={disabled}
                        onChange={(event) =>
                          updateField(index, { role: event.target.value })
                        }
                      />
                    </TableCell>
                    <TableCell>
                      <Button
                        type="button"
                        variant="ghost"
                        size="sm"
                        disabled={disabled}
                        aria-label={`${SETTINGS_MESSAGES.removeMappingRow} ${
                          sourceMapping.shortName.trim() ||
                          SETTINGS_MESSAGES.rowNumber(index)
                        }`}
                        onClick={() => setPendingRemoveIndex(index)}
                      >
                        <Trash2 aria-hidden="true" />
                        {SETTINGS_MESSAGES.removeMappingRow}
                      </Button>
                    </TableCell>
                  </TableRow>
                );
              })}
            </TableBody>
          </Table>
        </div>
      )}

      <ConfirmDialog
        open={pendingRemoveIndex !== null}
        title={SETTINGS_MESSAGES.deleteMappingTitle}
        message={SETTINGS_MESSAGES.deleteMappingMessage(pendingLabel)}
        confirmLabel={SETTINGS_MESSAGES.deleteConfirm}
        onConfirm={handleConfirmRemove}
        onCancel={() => setPendingRemoveIndex(null)}
      />
    </div>
  );
}
