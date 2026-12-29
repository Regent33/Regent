'use client';
// The agent map in the chat box, after Claude Code's: while this chat has
// background agents working for it, a chip ("2 agents", their characters
// overlapping) springs open a map of them (AgentMapPanel). View work opens
// an agent's transcript over the chat, outside the popover, so the popover
// closing never takes the transcript with it.
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Popover } from '@/shared/ui/Popover';
import { AgentCharacter } from '@/shared/ui/shades/AgentCharacter';
import { defaultLook } from '@/shared/ui/shades/characters';
import type { JobView } from '@/features/jobs/domain/jobs';
import { useSessionJobs } from '@/features/jobs/viewmodels/useJobs';
import { AgentMapPanel } from '@/features/jobs/presentation/AgentMapPanel';
import { JobWork } from '@/features/jobs/presentation/JobWork';

/** The chip shows this many characters; the count says the rest. */
const CAST = 3;

export function AgentMap({ sessionId, busy }: { sessionId: string | undefined; busy: boolean }) {
  const s = t().jobs;
  const jobs = useSessionJobs(sessionId);
  const [open, setOpen] = useState<string | null>(null);
  const [viewing, setViewing] = useState<JobView | null>(null);
  return (
    <>
      {jobs.length > 0 && (
        <Popover
          label={s.mapTitle}
          side="up"
          align="left"
          width="w-[24rem]"
          trigger={(props) => (
            <button
              type="button"
              {...props}
              aria-label={s.mapOpen(jobs.length)}
              title={s.mapOpen(jobs.length)}
              className="flex h-8 shrink-0 items-center gap-1.5 rounded-full px-2 text-xs text-text-secondary transition-colors hover:bg-hover hover:text-text-primary"
            >
              <span className="flex -space-x-1">
                {jobs.slice(0, CAST).map((j) => (
                  <AgentCharacter key={j.id} look={defaultLook(j.id)} px={1} alive />
                ))}
              </span>
              {s.agents(jobs.length)}
            </button>
          )}
        >
          {(close) => (
            <AgentMapPanel
              jobs={jobs}
              busy={busy}
              open={open}
              onOpen={setOpen}
              onView={(job) => {
                close();
                setViewing(job);
              }}
              onClose={close}
            />
          )}
        </Popover>
      )}
      {viewing !== null && <JobWork job={viewing} onClose={() => setViewing(null)} />}
    </>
  );
}
