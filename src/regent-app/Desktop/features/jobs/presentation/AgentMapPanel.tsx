'use client';
// What the agent map shows (AgentMap holds the chip and the popover): this
// chat's main agent, then each background agent working for it in a little
// tree, with its character, what it did last, how long it has run and how
// many steps it has taken. A click opens one agent: its state, its last step,
// View work (its transcript) and Stop agent.
import { t } from '@/shared/i18n/t';
import { useActiveModel } from '@/shared/state/deaconBus';
import { displayModel } from '@/shared/ui/displayModel';
import { AgentCharacter } from '@/shared/ui/shades/AgentCharacter';
import { GlassShades } from '@/shared/ui/shades/GlassShades';
import { CloseIcon } from '@/shared/ui/icons';
import { defaultLook } from '@/shared/ui/shades/characters';
import { type JobView, pauseText } from '@/features/jobs/domain/jobs';
import { cancelJob } from '@/features/jobs/viewmodels/useJobs';
import { useAge } from '@/features/jobs/viewmodels/useAge';

/** A background agent's character: from its id, so it keeps one look all run. */
const lookOf = (job: JobView) => defaultLook(job.id);

function Facts({ job }: { job: JobView }) {
  const s = t().jobs;
  const age = useAge(job.createdAt);
  return (
    <span className="shrink-0 text-right text-[11px] leading-tight tabular-nums text-text-tertiary">
      <span className="block">{s.elapsed(age)}</span>
      <span className="block">{job.step === 0 ? s.starting : s.step(job.step)}</span>
    </span>
  );
}

function AgentRow({ job, onOpen }: { job: JobView; onOpen: () => void }) {
  const s = t().jobs;
  return (
    <li className="relative pl-4 before:absolute before:top-1/2 before:left-0 before:h-px before:w-3 before:bg-stroke-secondary">
      <button
        type="button"
        aria-label={s.openAgent(job.label)}
        onClick={onOpen}
        className="flex w-full items-center gap-2.5 rounded-lg px-2 py-1.5 text-left transition-colors hover:bg-hover"
      >
        <AgentCharacter look={lookOf(job)} px={2} alive />
        <span className="min-w-0 flex-1">
          <span className="block truncate text-[13px] font-medium text-text-primary">{job.label}</span>
          <span className="block truncate font-mono text-[11px] text-text-tertiary">
            {job.lastActivity ?? (job.state === 'queued' ? s.queued : s.starting)}
          </span>
        </span>
        <Facts job={job} />
        <span aria-hidden className="text-text-tertiary">›</span>
      </button>
    </li>
  );
}

function AgentDetail({ job, onBack, onView }: { job: JobView; onBack: () => void; onView: () => void }) {
  const s = t().jobs;
  const age = useAge(job.createdAt);
  const state = job.cancelRequested ? s.cancelling : job.state === 'queued' ? s.queued : (pauseText(job) ?? s.stateWorking);
  return (
    <div className="space-y-3 p-3">
      <button type="button" onClick={onBack} className="text-xs text-text-secondary hover:text-text-primary">
        ‹ {s.back}
      </button>
      <div className="flex items-center gap-3">
        <AgentCharacter look={lookOf(job)} px={3} alive />
        <div className="min-w-0">
          <p className="truncate text-sm font-semibold text-text-primary">{job.label}</p>
          <p className="text-xs text-text-tertiary">
            <span className="font-medium text-text-secondary">{state}</span> · {s.elapsed(age)} ·{' '}
            {job.step === 0 ? s.starting : s.step(job.step)}
          </p>
        </div>
      </div>
      {job.lastActivity !== undefined && (
        <p className="text-xs text-text-tertiary">
          {s.last}{' '}
          <span className="font-mono text-text-secondary" title={job.lastActivity}>
            {job.lastActivity}
          </span>
        </p>
      )}
      <div className="flex gap-2">
        <button type="button" onClick={onView} className="rounded-md bg-hover px-3 py-1.5 text-sm text-text-primary hover:bg-surface-tertiary">
          {s.view}
        </button>
        <button
          type="button"
          disabled={job.cancelRequested}
          onClick={() => cancelJob(job.id)}
          className="rounded-md bg-hover px-3 py-1.5 text-sm text-danger hover:bg-surface-tertiary disabled:opacity-50"
        >
          {job.cancelRequested ? s.cancelling : s.stopAgent}
        </button>
      </div>
    </div>
  );
}

export function AgentMapPanel({ jobs, busy, open, onOpen, onView, onClose }: {
  jobs: readonly JobView[];
  busy: boolean;
  /** The agent shown on its own, or none for the map. */
  open: string | null;
  onOpen: (id: string | null) => void;
  onView: (job: JobView) => void;
  onClose: () => void;
}) {
  const s = t().jobs;
  const model = useActiveModel();
  const job = jobs.find((j) => j.id === open);
  if (job !== undefined) return <AgentDetail job={job} onBack={() => onOpen(null)} onView={() => onView(job)} />;
  return (
    <div className="p-2">
      <div className="flex items-start justify-between px-2 pt-1 pb-2">
        <div>
          <p className="text-[15px] font-semibold text-text-primary">{s.mapTitle}</p>
          <p className="text-xs text-text-tertiary">{s.agents(jobs.length)}</p>
        </div>
        <button type="button" aria-label={s.close} onClick={onClose} className="cursor-pointer rounded-md p-1.5 text-text-tertiary hover:bg-hover hover:text-text-primary">
          <CloseIcon className="size-3.5" />
        </button>
      </div>
      <div className="flex items-center gap-2.5 rounded-lg bg-hover px-2 py-2">
        <span className="grid w-7 shrink-0 place-items-center">
          <GlassShades px={1} float={false} />
        </span>
        <span className="min-w-0">
          <span className="block text-[13px] font-medium text-text-primary">{s.main}</span>
          <span className="block truncate text-[11px] text-text-tertiary">
            {[model !== undefined && model !== '' ? displayModel(model) : null, busy ? s.mainWorking : s.mainIdle].filter(Boolean).join(' · ')}
          </span>
        </span>
      </div>
      <ul className="mt-1 ml-5 space-y-0.5 border-l border-stroke-secondary">
        {jobs.map((j) => (
          <AgentRow key={j.id} job={j} onOpen={() => onOpen(j.id)} />
        ))}
      </ul>
    </div>
  );
}
