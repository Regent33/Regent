'use client';
// What a background job is doing: its worker's transcript, read-only. The job
// keeps working underneath; pausing it and telling it something is on its card
// (JobCard), and what it was told shows here.
import { useEffect, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { deaconRequest } from '@/shared/infrastructure/rpc/client';
import type { TranscriptItem } from '@/shared/kernel/transcript';
import { Loader } from '@/shared/ui/Loader';
import { Overlay, Pane } from '@/shared/ui/Overlay';
import { Transcript } from '@/shared/ui/Transcript';
import { type HistoryRow, rowToItems } from '@/features/chat/data/eventDetails';
import type { JobView } from '@/features/jobs/domain/jobs';
import { jobSessionId } from '@/features/jobs/viewmodels/useJobs';

// ponytail: re-reads the stored transcript every 3 s while open, like the
// file explorer's poll. Subscribe to the worker's own events if this lags.
const REFRESH_MS = 3000;

type Work = { readonly items: readonly TranscriptItem[] } | { readonly error: string };

export function JobWork({ job, onClose }: { job: JobView; onClose: () => void }) {
  const s = t().jobs;
  const [work, setWork] = useState<Work | undefined>(undefined);

  useEffect(() => {
    let alive = true;
    const load = async () => {
      const sessionId = await jobSessionId(job.id);
      if (sessionId === undefined) return;
      const history = await deaconRequest<HistoryRow[]>('session.history', { session_id: sessionId });
      if (!alive) return;
      if (!history.ok) setWork({ error: history.error.message });
      else if (Array.isArray(history.value)) {
        const items = history.value.flatMap(rowToItems);
        // Unchanged since the last read: keep the same list, so the view
        // does not jump back to the bottom while someone is reading.
        setWork((prev) =>
          prev !== undefined && 'items' in prev && prev.items.length === items.length ? prev : { items },
        );
      }
    };
    void load();
    const id = setInterval(() => void load(), REFRESH_MS);
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    window.addEventListener('keydown', onKey);
    return () => {
      alive = false;
      clearInterval(id);
      window.removeEventListener('keydown', onKey);
    };
  }, [job.id, onClose]);

  return (
    <Overlay label={s.workTitle(job.label)} closeLabel={s.close} onClose={onClose}>
      <Pane className="m-2 flex flex-col">
        <header className="border-b border-stroke-tertiary px-5 py-3.5 pr-14">
          <h2 className="truncate text-base font-[620] text-text-primary">{job.label}</h2>
          <p className="text-xs text-text-tertiary">{s.readOnly}</p>
          <p className="text-xs text-text-tertiary">{s.undoNote(job.id)}</p>
        </header>
        <div className="soft-ends min-h-0 flex-1 overflow-y-auto">
          {work === undefined ? (
            <div className="flex h-full items-center justify-center">
              <Loader />
            </div>
          ) : 'error' in work ? (
            <p role="alert" className="p-5 text-sm text-danger">
              {s.loadFailed(work.error)}
            </p>
          ) : work.items.length === 0 ? (
            <p className="p-5 text-sm text-text-secondary">{s.noWork}</p>
          ) : (
            <Transcript items={work.items} busy={false} stickToBottom bottomClearance="h-6" />
          )}
        </div>
      </Pane>
    </Overlay>
  );
}
