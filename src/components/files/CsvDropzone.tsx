import { useEffect, useRef, type DragEvent } from 'react';
import { listen } from '@tauri-apps/api/event';
import { open } from '@tauri-apps/plugin-dialog';
import { Upload } from 'lucide-react';
import { Button } from '@/components/ui/button';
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
      className="flex flex-wrap items-center gap-2"
      onDragOver={handleDragOver}
      onDrop={handleDrop}
    >
      <Button
        variant="default"
        onClick={() => {
          void handleChooseFiles();
        }}
        disabled={disabled}
      >
        <Upload />
        {UI_MESSAGES.chooseCsvFiles}
      </Button>
      <span className="text-sm text-muted-foreground">
        {UI_MESSAGES.dropCsvHint}
      </span>
    </div>
  );
}
