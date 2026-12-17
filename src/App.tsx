import { useMemo } from 'react';
import { RouterProvider } from 'react-router-dom';
import { Toaster } from '@/components/ui/sonner';
import { TooltipProvider } from '@/components/ui/tooltip';
import { TimelogSessionProvider } from '@/context/TimelogSessionContext';
import { createAppRouter } from '@/routes/router';

export default function App() {
  const router = useMemo(() => createAppRouter(), []);

  return (
    <TooltipProvider>
      <TimelogSessionProvider>
        <RouterProvider router={router} />
        <Toaster />
      </TimelogSessionProvider>
    </TooltipProvider>
  );
}
