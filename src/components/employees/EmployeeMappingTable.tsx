import { Pencil, Trash2 } from 'lucide-react';
import { Button } from '@/components/ui/button';
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@/components/ui/table';
import { UI_MESSAGES } from '@/constants/ui';
import type { EmployeeMapping } from '@/models/generated/bindings';
import type { MappingFieldError } from '@/hooks/useEmployeeMappings';

export interface EmployeeMappingTableProps {
  mappings: EmployeeMapping[];
  fieldErrors?: MappingFieldError[];
  disabled?: boolean;
  onEdit: (index: number) => void;
  onDelete: (index: number) => void;
}

function errorsForField(
  fieldErrors: MappingFieldError[],
  index: number,
  field: string,
): MappingFieldError[] {
  return fieldErrors.filter(
    (error) => error.index === index && error.field === field,
  );
}

function FieldCell({
  value,
  errors,
}: {
  value: string;
  errors: MappingFieldError[];
}) {
  return (
    <TableCell className="align-top whitespace-normal">
      <span>{value || <span className="text-muted-foreground">—</span>}</span>
      {errors.map((error, errorIndex) => (
        <p
          key={`${error.field}-${errorIndex}`}
          className="mt-1 text-xs text-destructive"
          role="alert"
        >
          {error.reason}
        </p>
      ))}
    </TableCell>
  );
}

export function EmployeeMappingTable({
  mappings,
  fieldErrors = [],
  disabled = false,
  onEdit,
  onDelete,
}: EmployeeMappingTableProps) {
  return (
    <div className="rounded-lg border bg-card">
      <Table>
        <TableHeader>
          <TableRow>
            <TableHead className="w-16">{UI_MESSAGES.employeeTableIndex}</TableHead>
            <TableHead>{UI_MESSAGES.employeeShortName}</TableHead>
            <TableHead>{UI_MESSAGES.employeeFullName}</TableHead>
            <TableHead>{UI_MESSAGES.employeeRole}</TableHead>
            <TableHead className="w-40 text-right">
              {UI_MESSAGES.employeeTableActions}
            </TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {mappings.map((mapping, index) => (
            <TableRow key={`${index}-${mapping.shortName}`}>
              <TableCell className="align-top">{index + 1}</TableCell>
              <FieldCell
                value={mapping.shortName}
                errors={errorsForField(fieldErrors, index, 'shortName')}
              />
              <FieldCell
                value={mapping.fullName}
                errors={errorsForField(fieldErrors, index, 'fullName')}
              />
              <FieldCell
                value={mapping.role}
                errors={errorsForField(fieldErrors, index, 'role')}
              />
              <TableCell className="align-top text-right whitespace-nowrap">
                <div className="inline-flex items-center gap-1">
                  <Button
                    variant="ghost"
                    size="sm"
                    onClick={() => onEdit(index)}
                    disabled={disabled}
                    aria-label={`${UI_MESSAGES.edit} ${mapping.shortName}`}
                  >
                    <Pencil />
                    {UI_MESSAGES.edit}
                  </Button>
                  <Button
                    variant="ghost"
                    size="sm"
                    onClick={() => onDelete(index)}
                    disabled={disabled}
                    aria-label={`${UI_MESSAGES.remove} ${mapping.shortName}`}
                  >
                    <Trash2 />
                    {UI_MESSAGES.remove}
                  </Button>
                </div>
              </TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </div>
  );
}
