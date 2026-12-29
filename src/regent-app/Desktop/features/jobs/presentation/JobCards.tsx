'use client';
// The live jobs a chat started, stacked just above its composer.
import { useSessionJobs } from '@/features/jobs/viewmodels/useJobs';
import { JobCard } from '@/features/jobs/presentation/JobCard';

export function JobCards({ sessionId }: { sessionId: string | undefined }) {
  const jobs = useSessionJobs(sessionId);
  if (jobs.length === 0) return null;
  return (
    <div className="mx-auto mb-2 flex w-full max-w-192 flex-col gap-1.5 px-6">
      {jobs.map((job) => (
        <JobCard key={job.id} job={job} />
      ))}
    </div>
  );
}

