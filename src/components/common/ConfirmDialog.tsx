import type { KeyboardEvent, ReactNode } from 'react';
import { AlertTriangle } from 'lucide-react';
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog';
import { UI_MESSAGES } from '@/constants/ui';
import { Button } from './Button';

export interface ConfirmDialogProps {
  open: boolean;
  modal?: boolean;
  title?: ReactNode;
  message: ReactNode;
  confirmLabel?: string;
  cancelLabel?: string;
  confirming?: boolean;
  onConfirm: () => void;
  onCancel: () => void;
}

export function ConfirmDialog({
  open,
  modal = true,
  title = UI_MESSAGES.confirmTitle,
  message,
  confirmLabel = UI_MESSAGES.confirm,
  cancelLabel = UI_MESSAGES.cancel,
  confirming = false,
  onConfirm,
  onCancel,
}: ConfirmDialogProps) {
  const handleKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.key !== 'Enter' || confirming) {
      return;
    }
    const target = event.target as HTMLElement | null;
    if (target?.tagName === 'BUTTON' || target?.tagName === 'A') {
      return;
    }
    event.preventDefault();
    onConfirm();
  };

  return (
    <Dialog
      open={open}
      modal={modal}
      onOpenChange={(nextOpen) => {
        if (!nextOpen && !confirming) {
          onCancel();
        }
      }}
    >
      <DialogContent showCloseButton={false} onKeyDown={handleKeyDown}>
        <DialogHeader>
          <DialogTitle className="flex items-center gap-2">
            <AlertTriangle
              className="size-5 text-destructive"
              aria-hidden="true"
            />
            {title}
          </DialogTitle>
          <DialogDescription>{message}</DialogDescription>
        </DialogHeader>
        <DialogFooter>
          <Button variant="secondary" onClick={onCancel} disabled={confirming}>
            {cancelLabel}
          </Button>
          <Button
            variant="danger"
            onClick={onConfirm}
            disabled={confirming}
            autoFocus
          >
            {confirming ? UI_MESSAGES.processing : confirmLabel}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
