import { useEffect, useState } from 'react';
import { Plus, Save } from 'lucide-react';
import { toast } from 'sonner';
import { ConfirmDialog } from '@/components/common/ConfirmDialog';
import { EmptyState } from '@/components/common/EmptyState';
import { ErrorBanner } from '@/components/common/ErrorBanner';
import { EmployeeMappingForm } from '@/components/employees/EmployeeMappingForm';
import { EmployeeMappingTable } from '@/components/employees/EmployeeMappingTable';
import { Button } from '@/components/ui/button';
import { Skeleton } from '@/components/ui/skeleton';
import { UI_MESSAGES } from '@/constants/ui';
import { useEmployeeMappings } from '@/hooks/useEmployeeMappings';
import type { EmployeeMapping } from '@/models/generated/bindings';

export default function EmployeesPage() {
  const {
    mappings,
    loading,
    saving,
    dirty,
    error,
    fieldErrors,
    clearError,
    loadMappings,
    addMapping,
    updateMapping,
    removeMapping,
    saveMappings,
  } = useEmployeeMappings();

  const [formOpen, setFormOpen] = useState(false);
  const [editingIndex, setEditingIndex] = useState<number | null>(null);
  const [pendingDeleteIndex, setPendingDeleteIndex] = useState<number | null>(
    null,
  );

  useEffect(() => {
    void loadMappings();
  }, [loadMappings]);

  const openAddForm = () => {
    setEditingIndex(null);
    setFormOpen(true);
  };

  const openEditForm = (index: number) => {
    setEditingIndex(index);
    setFormOpen(true);
  };

  const handleFormSubmit = (mapping: EmployeeMapping) => {
    if (editingIndex === null) {
      addMapping(mapping);
    } else {
      updateMapping(editingIndex, mapping);
    }
    setFormOpen(false);
  };

  const handleConfirmDelete = () => {
    if (pendingDeleteIndex !== null) {
      removeMapping(pendingDeleteIndex);
    }
    setPendingDeleteIndex(null);
  };

  const handleSave = async () => {
    const success = await saveMappings();
    if (success) {
      toast.success(UI_MESSAGES.employeesSaved);
    }
  };

  const pendingDelete =
    pendingDeleteIndex !== null ? mappings[pendingDeleteIndex] : undefined;
  const initialEditValue =
    editingIndex !== null ? mappings[editingIndex] : undefined;

  return (
    <section
      className="page-section"
      aria-labelledby="employees-page-title"
    >
      <header className="page-header">
        <h2 id="employees-page-title" className="page-title">
          {UI_MESSAGES.employeesPageTitle}
        </h2>
        <div className="flex flex-wrap items-center gap-2">
          <Button onClick={openAddForm} disabled={loading || saving}>
            <Plus />
            {UI_MESSAGES.addEmployee}
          </Button>
          <Button
            variant="outline"
            onClick={() => void handleSave()}
            disabled={!dirty || loading || saving}
          >
            <Save />
            {saving ? UI_MESSAGES.saving : UI_MESSAGES.saveMappings}
          </Button>
        </div>
      </header>

      {error ? (
        <ErrorBanner
          message={error}
          title={UI_MESSAGES.employeesLoadErrorTitle}
          onDismiss={clearError}
        />
      ) : null}

      {loading ? (
        <div className="loading-panel" role="status" aria-label={UI_MESSAGES.loading}>
          <Skeleton className="h-10 w-full" />
          <Skeleton className="h-10 w-full" />
          <Skeleton className="h-10 w-full" />
        </div>
      ) : mappings.length === 0 ? (
        <EmptyState
          title={UI_MESSAGES.employeesEmptyTitle}
          description={UI_MESSAGES.employeesEmptyDescription}
          action={
            <Button onClick={openAddForm} disabled={saving}>
              <Plus />
              {UI_MESSAGES.addEmployee}
            </Button>
          }
        />
      ) : (
        <EmployeeMappingTable
          mappings={mappings}
          fieldErrors={fieldErrors}
          disabled={saving}
          onEdit={openEditForm}
          onDelete={setPendingDeleteIndex}
        />
      )}

      <EmployeeMappingForm
        open={formOpen}
        mode={editingIndex === null ? 'add' : 'edit'}
        initial={initialEditValue}
        targetIndex={editingIndex ?? undefined}
        fieldErrors={fieldErrors}
        saving={saving}
        onSubmit={handleFormSubmit}
        onCancel={() => setFormOpen(false)}
      />

      <ConfirmDialog
        open={pendingDeleteIndex !== null}
        title={UI_MESSAGES.employeeDeleteTitle}
        message={
          pendingDelete
            ? `${UI_MESSAGES.employeeDeleteConfirm} ${pendingDelete.shortName}?`
            : ''
        }
        confirmLabel={UI_MESSAGES.employeeDeleteConfirm}
        onConfirm={handleConfirmDelete}
        onCancel={() => setPendingDeleteIndex(null)}
      />
    </section>
  );
}
