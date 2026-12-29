'use client';
// "1 job running" in the titlebar, visible from any page. A click opens the
// chat that started the oldest running job, where its card lives.
import { t } from '@/shared/i18n/t';
import { useRouter } from '@/shared/infrastructure/router/adapter';
import { useJobs } from '@/features/jobs/viewmodels/useJobs';
import { JobSpinner } from '@/features/jobs/presentation/JobSpinner';

export function JobChip() {
  const s = t().jobs;
  const router = useRouter();
  const jobs = useJobs();
  if (jobs.length === 0) return null;
  const parent = jobs.find((j) => j.parentSessionId !== undefined)?.parentSessionId;

  return (
    <button
      type="button"
      title={parent === undefined ? undefined : s.openChat}
      disabled={parent === undefined}
      className="my-auto mr-1 flex cursor-pointer items-center gap-1.5 rounded-md px-2.5 py-1 text-xs text-text-secondary transition-colors duration-100 hover:bg-hover hover:text-text-primary disabled:cursor-default disabled:hover:bg-transparent"
      onClick={() => {
        if (parent !== undefined) router.push(`/?id=${encodeURIComponent(parent)}`);
      }}
    >
      <JobSpinner />
      <span role="status">{s.running(jobs.length)}</span>
    </button>
  );
}
