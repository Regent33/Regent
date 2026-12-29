'use client';
// Closing Regent while jobs run stops them: they live in this window's
// deacon, and the next boot marks them interrupted. So a close with jobs
// running asks first, with Cancel and Close (workers T7). A job host that
// outlives the app is deliberately not built yet. Edits in the code editor
// that aren't saved would be gone too, so they are asked about as well.
import { useEffect, useRef, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { windowControls } from '@/shared/infrastructure/window/controls';
import { ConfirmDialog } from '@/shared/ui/ConfirmDialog';
import { closeWarning } from '@/features/jobs/domain/jobs';
import { useJobs } from '@/features/jobs/viewmodels/useJobs';
import { unsavedFiles } from '@/features/workspace/domain/unsavedEdits';

export function CloseGuard() {
  const s = t().jobs;
  const running = useJobs().length;
  const runningRef = useRef(running);
  runningRef.current = running;
  const [asking, setAsking] = useState(false);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let alive = true;
    void windowControls
      .guardClose(() => {
        const hold = runningRef.current > 0 || unsavedFiles().length > 0;
        if (hold) setAsking(true);
        return hold;
      })
      .then((fn) => {
        if (alive) unlisten = fn;
        else fn();
      });
    return () => {
      alive = false;
      unlisten?.();
    };
  }, []);

  if (!asking) return null;
  const files = unsavedFiles();
  const warning = [closeWarning(running), files.length > 0 ? s.closeUnsaved(files.join(', ')) : undefined].filter(Boolean).join(' ');
  if (warning === '') return null;
  return (
    <ConfirmDialog
      title={s.closeTitle}
      description={warning}
      cancelLabel={s.keepOpen}
      confirmLabel={s.closeAnyway}
      onCancel={() => setAsking(false)}
      onConfirm={() => {
        setAsking(false);
        windowControls.destroy();
      }}
    />
  );
}
