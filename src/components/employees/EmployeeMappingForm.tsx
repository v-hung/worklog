import { useEffect, useState, type FormEvent } from 'react';
import { Button } from '@/components/ui/button';
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { UI_MESSAGES } from '@/constants/ui';
import type { EmployeeMapping } from '@/models/generated/bindings';
import type { MappingFieldError } from '@/hooks/useEmployeeMappings';

export interface EmployeeMappingFormProps {
  open: boolean;
  mode: 'add' | 'edit';
  initial?: EmployeeMapping;
  targetIndex?: number;
  fieldErrors?: MappingFieldError[];
  saving?: boolean;
  onSubmit: (mapping: EmployeeMapping) => void;
  onCancel: () => void;
}

const EMPTY_MAPPING: EmployeeMapping = {
  shortName: '',
  fullName: '',
  role: '',
};

function fieldErrorMessages(
  fieldErrors: MappingFieldError[],
  targetIndex: number | undefined,
  field: string,
): string[] {
  if (targetIndex === undefined) {
    return [];
  }
  return fieldErrors
    .filter((error) => error.index === targetIndex && error.field === field)
    .map((error) => error.reason);
}

export function EmployeeMappingForm({
  open,
  mode,
  initial,
  targetIndex,
  fieldErrors = [],
  saving = false,
  onSubmit,
  onCancel,
}: EmployeeMappingFormProps) {
  const [shortName, setShortName] = useState('');
  const [fullName, setFullName] = useState('');
  const [role, setRole] = useState('');

  useEffect(() => {
    if (!open) {
      return;
    }
    const source = initial ?? EMPTY_MAPPING;
    setShortName(source.shortName);
    setFullName(source.fullName);
    setRole(source.role);
  }, [open, initial]);

  const handleSubmit = (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    onSubmit({ shortName, fullName, role });
  };

  const shortErrors = fieldErrorMessages(fieldErrors, targetIndex, 'shortName');
  const fullErrors = fieldErrorMessages(fieldErrors, targetIndex, 'fullName');
  const roleErrors = fieldErrorMessages(fieldErrors, targetIndex, 'role');

  return (
    <Dialog
      open={open}
      onOpenChange={(nextOpen) => {
        if (!nextOpen) {
          onCancel();
        }
      }}
    >
      <DialogContent>
        <DialogHeader>
          <DialogTitle>
            {mode === 'add'
              ? UI_MESSAGES.addEmployee
              : UI_MESSAGES.editEmployee}
          </DialogTitle>
          <DialogDescription>
            {UI_MESSAGES.employeesEmptyDescription}
          </DialogDescription>
        </DialogHeader>
        <form className="flex flex-col gap-4" onSubmit={handleSubmit} noValidate>
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="employee-short-name">
              {UI_MESSAGES.employeeShortName}
            </Label>
            <Input
              id="employee-short-name"
              value={shortName}
              onChange={(event) => setShortName(event.target.value)}
              placeholder={UI_MESSAGES.employeeShortNamePlaceholder}
              aria-invalid={shortErrors.length > 0}
              required
            />
            {shortErrors.map((message, index) => (
              <p
                key={`${message}-${index}`}
                className="text-xs text-destructive"
                role="alert"
              >
                {message}
              </p>
            ))}
          </div>
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="employee-full-name">
              {UI_MESSAGES.employeeFullName}
            </Label>
            <Input
              id="employee-full-name"
              value={fullName}
              onChange={(event) => setFullName(event.target.value)}
              placeholder={UI_MESSAGES.employeeFullNamePlaceholder}
              aria-invalid={fullErrors.length > 0}
              required
            />
            {fullErrors.map((message, index) => (
              <p
                key={`${message}-${index}`}
                className="text-xs text-destructive"
                role="alert"
              >
                {message}
              </p>
            ))}
          </div>
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="employee-role">
              {UI_MESSAGES.employeeRole}
            </Label>
            <Input
              id="employee-role"
              value={role}
              onChange={(event) => setRole(event.target.value)}
              placeholder={UI_MESSAGES.employeeRolePlaceholder}
              aria-invalid={roleErrors.length > 0}
            />
            {roleErrors.map((message, index) => (
              <p
                key={`${message}-${index}`}
                className="text-xs text-destructive"
                role="alert"
              >
                {message}
              </p>
            ))}
          </div>
          <DialogFooter>
            <Button
              type="button"
              variant="secondary"
              onClick={onCancel}
              disabled={saving}
            >
              {UI_MESSAGES.cancel}
            </Button>
            <Button type="submit" disabled={saving}>
              {saving ? UI_MESSAGES.saving : UI_MESSAGES.confirm}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
