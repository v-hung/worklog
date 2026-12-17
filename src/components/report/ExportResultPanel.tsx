import { AlertTriangle } from 'lucide-react';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Badge } from '@/components/ui/badge';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@/components/ui/table';
import { UI_MESSAGES, WARNING_MESSAGES } from '@/constants/ui';
import type { ExportResult } from '@/models/generated/bindings';

export interface ExportResultPanelProps {
  result: ExportResult;
}

export function ExportResultPanel({ result }: ExportResultPanelProps) {
  return (
    <Card aria-label={UI_MESSAGES.exportResultTitle}>
      <CardHeader>
        <CardTitle>{UI_MESSAGES.exportResultTitle}</CardTitle>
      </CardHeader>
      <CardContent className="flex flex-col gap-4">
        <dl className="grid gap-2 text-sm md:grid-cols-2">
          <div>
            <dt className="font-medium">{UI_MESSAGES.exportFileName}</dt>
            <dd data-testid="export-file-name">{result.fileName}</dd>
          </div>
          <div>
            <dt className="font-medium">{UI_MESSAGES.exportOutputPath}</dt>
            <dd className="break-all text-muted-foreground">
              {result.outputPath}
            </dd>
          </div>
          <div>
            <dt className="font-medium">{UI_MESSAGES.exportEmployees}</dt>
            <dd>{result.employeesExported}</dd>
          </div>
          <div>
            <dt className="font-medium">
              {UI_MESSAGES.exportRecalculatedCells}
            </dt>
            <dd>{result.recalculatedCells}</dd>
          </div>
        </dl>

        <div>
          <p className="mb-1 text-sm font-medium">{UI_MESSAGES.exportSheets}</p>
          <div className="flex flex-wrap gap-1">
            {result.sheetNames.map((sheet) => (
              <Badge key={sheet} variant="secondary">
                {sheet}
              </Badge>
            ))}
          </div>
        </div>

        <div>
          <p className="mb-2 text-sm font-medium">
            {UI_MESSAGES.exportWarnings}
          </p>
          {result.warnings.length === 0 ? (
            <p className="text-sm text-muted-foreground">
              {UI_MESSAGES.exportNoWarnings}
            </p>
          ) : (
            <Alert>
              <AlertTriangle />
              <AlertTitle>{UI_MESSAGES.exportWarnings}</AlertTitle>
              <AlertDescription>
                <Table>
                  <TableHeader>
                    <TableRow>
                      <TableHead>{UI_MESSAGES.employeeTableIndex}</TableHead>
                      <TableHead>{UI_MESSAGES.warningsTitle}</TableHead>
                    </TableRow>
                  </TableHeader>
                  <TableBody>
                    {result.warnings.map((warning, index) => (
                      <TableRow key={`${warning.code}-${index}`}>
                        <TableCell>
                          <Badge variant="outline">{warning.code}</Badge>
                        </TableCell>
                        <TableCell className="whitespace-normal">
                          <p>
                            {warning.message.trim() ||
                              WARNING_MESSAGES[warning.code]}
                          </p>
                          {warning.fileName ? (
                            <p className="mt-1 text-xs text-muted-foreground">
                              {warning.fileName}
                              {warning.line > 0
                                ? ` • Dòng ${warning.line}`
                                : ''}
                            </p>
                          ) : null}
                        </TableCell>
                      </TableRow>
                    ))}
                  </TableBody>
                </Table>
              </AlertDescription>
            </Alert>
          )}
        </div>
      </CardContent>
    </Card>
  );
}
