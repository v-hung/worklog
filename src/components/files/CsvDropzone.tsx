import { useEffect, useRef, type DragEvent } from 'react';
import { listen } from '@tauri-apps/api/event';
import { open } from '@tauri-apps/plugin-dialog';
import { FilePlus2, Upload } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { TIMELOG_MESSAGES } from '@/constants/timelog';
import { UI_MESSAGES } from '@/constants/ui';

export interface CsvDropzoneProps {
  onImportPaths: (paths: string[]) => void | Promise<void>;
  disabled?: boolean;
}

type DragDropPayload = {
  paths?: string[];
};

export function CsvDropzone({
  onImportPaths,
  disabled = false,
}: CsvDropzoneProps) {
  const onImportPathsRef = useRef(onImportPaths);
  onImportPathsRef.current = onImportPaths;

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let cancelled = false;

    void listen<DragDropPayload>('tauri://drag-drop', (event) => {
      const paths = event.payload?.paths ?? [];
      if (paths.length > 0) {
        void onImportPathsRef.current(paths);
      }
    })
      .then((cleanup) => {
        if (cancelled) {
          cleanup();
        } else {
          unlisten = cleanup;
        }
      })
      .catch(() => {
        // The drag-drop listener is optional outside the Tauri runtime.
      });

    return () => {
      cancelled = true;
      unlisten?.();
    };
  }, []);

  const handleChooseFiles = async () => {
    try {
      const selection = await open({
        multiple: true,
        filters: [{ name: 'CSV', extensions: ['csv'] }],
      });
      if (!selection) {
        return;
      }
      const paths = Array.isArray(selection) ? selection : [selection];
      if (paths.length > 0) {
        await onImportPathsRef.current(paths);
      }
    } catch {
      // Dialog errors are surfaced through the page error state if needed.
    }
  };

  const handleDragOver = (event: DragEvent<HTMLDivElement>) => {
    event.preventDefault();
  };

  const handleDrop = (event: DragEvent<HTMLDivElement>) => {
    event.preventDefault();
  };

  return (
    <div
      className="flex flex-wrap items-center gap-x-3 gap-y-2 rounded-lg border border-dashed border-input bg-background/60 px-3 py-2"
      onDragOver={handleDragOver}
      onDrop={handleDrop}
    >
      <Button
        variant="default"
        size="sm"
        onClick={() => {
          void handleChooseFiles();
        }}
        disabled={disabled}
      >
        <Upload aria-hidden="true" />
        {UI_MESSAGES.chooseCsvFiles}
      </Button>
      <span className="inline-flex items-center gap-1.5 text-xs text-muted-foreground">
        <FilePlus2 className="size-3.5" aria-hidden="true" />
        {TIMELOG_MESSAGES.dropCsvHint}
      </span>
    </div>
  );
}
