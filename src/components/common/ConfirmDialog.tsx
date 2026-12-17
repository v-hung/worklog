import type { ReactNode } from 'react';
import { UI_MESSAGES } from '@/constants/ui';
import { Button } from './Button';

export interface ConfirmDialogProps {
  open: boolean;
  title?: string;
  message: ReactNode;
  confirmLabel?: string;
  cancelLabel?: string;
  confirming?: boolean;
  onConfirm: () => void;
  onCancel: () => void;
}

export function ConfirmDialog({
  open,
  title = UI_MESSAGES.confirmTitle,
  message,
  confirmLabel = UI_MESSAGES.confirm,
  cancelLabel = UI_MESSAGES.cancel,
  confirming = false,
  onConfirm,
  onCancel,
}: ConfirmDialogProps) {
  if (!open) {
    return null;
  }

  return (
    <div className="dialog-backdrop" role="presentation">
      <div
        className="dialog"
        role="dialog"
        aria-modal="true"
        aria-label={typeof title === 'string' ? title : UI_MESSAGES.confirmTitle}
      >
        <h2 className="dialog-title">{title}</h2>
        <div className="dialog-message">{message}</div>
        <div className="dialog-actions">
          <Button variant="secondary" onClick={onCancel} disabled={confirming}>
            {cancelLabel}
          </Button>
          <Button variant="danger" onClick={onConfirm} disabled={confirming}>
            {confirming ? UI_MESSAGES.processing : confirmLabel}
          </Button>
        </div>
      </div>
    </div>
  );
}
