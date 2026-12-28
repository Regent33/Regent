import { expect, test } from 'bun:test';
import {
  type JobView,
  closeWarning,
  jobNotification,
  liveCount,
  pauseText,
  reduceJobs,
  runningParents,
} from '@/features/jobs/domain/jobs';

const started = (id: string, parent: string): Parameters<typeof reduceJobs>[1] => ({
  type: 'started',
  params: { job_id: id, label: 'build the quiz', parent_session_id: parent },
  now: 1000,
});

// The card and the badge read one list. Progress moves the card; the end of
// the job takes it, and the sidebar spinner, away.
test('job.progress updates the card and job.finished clears the badge', () => {
  let jobs: readonly JobView[] = reduceJobs([], started('job-1', 'sess-chat'));
  expect(liveCount(jobs)).toBe(1);
  expect(runningParents(jobs).has('sess-chat')).toBe(true);

  jobs = reduceJobs(jobs, {
    type: 'progress',
    params: { job_id: 'job-1', step: 41, last_activity: 'terminal npm run build' },
  });
  expect(jobs[0]?.step).toBe(41);
  expect(jobs[0]?.lastActivity).toBe('terminal npm run build');

  jobs = reduceJobs(jobs, { type: 'finished', params: { job_id: 'job-1', state: 'finished' } });
  expect(liveCount(jobs)).toBe(0);
  expect(runningParents(jobs).has('sess-chat')).toBe(false);
});

// A late progress write (it trails by up to 2 s) must not resurrect a card.
test('progress for a job the list does not know is ignored', () => {
  const jobs = reduceJobs([], { type: 'progress', params: { job_id: 'job-x', step: 3 } });
  expect(jobs).toHaveLength(0);
});

// The list is the ledger's truth: it replaces what the events built, keeps
// only live work, and reads the progress fields.
test('a job.list snapshot replaces the jobs and keeps only live ones', () => {
  const jobs = reduceJobs(reduceJobs([], started('job-old', 'sess-a')), {
    type: 'listed',
    rows: [
      { id: 'job-1', label: 'deck', state: 'running', step: 2, last_activity: 'write_file a.md', parent_session_id: 'sess-b', created_at: 5 },
      { id: 'job-2', label: 'done', state: 'inconclusive', parent_session_id: 'sess-b', created_at: 1 },
      { bogus: true },
    ],
  });
  expect(jobs.map((j) => j.id)).toEqual(['job-1']);
  expect(jobs[0]?.lastActivity).toBe('write_file a.md');
});

// T7: closing the app stops running jobs, so closing with any running asks.
test('closing warns only while jobs run, and counts them', () => {
  expect(closeWarning(0)).toBeUndefined();
  expect(closeWarning(1)).toContain('1 job is running');
  expect(closeWarning(2)).toContain('2 jobs are running');
  expect(closeWarning(2)).toContain('interrupted');
});

// T7: the OS notification reports the job's real end, never "done" for a stop.
test('the finished notification names the job and its real state', () => {
  expect(jobNotification('build the quiz', 'finished')).toEqual({
    title: 'Background job finished',
    body: 'build the quiz',
  });
  expect(jobNotification('build the quiz', 'timed_out').title).toBe('Background job timed out');
});

// Asked and holding still are two things: the step it is on still ends first.
test('a job says it is pausing first, then paused, and nothing once resumed', () => {
  let jobs = reduceJobs(reduceJobs([], started('job-1', 'sess-a')), { type: 'pausing', id: 'job-1', pause: true });
  const says = () => jobs.map(pauseText)[0];
  expect(says()).toBe('Pausing after this step');
  jobs = reduceJobs(jobs, { type: 'held', params: { job_id: 'job-1' }, held: true });
  expect(says()).toBe('Paused');
  jobs = reduceJobs(jobs, { type: 'pausing', id: 'job-1', pause: false });
  expect(says()).toBeUndefined();
  // Paused again before the worker looked: it never went on.
  jobs = reduceJobs(jobs, { type: 'pausing', id: 'job-1', pause: true });
  expect(says()).toBe('Paused');
  jobs = reduceJobs(jobs, { type: 'held', params: { job_id: 'job-1' }, held: false });
  expect(says()).toBeUndefined();
});

// Paused from the CLI: this window hears it from the worker.
test('a pause asked for elsewhere shows on the card and in a fresh list', () => {
  const jobs = reduceJobs(reduceJobs([], started('job-1', 'sess-a')), {
    type: 'held',
    params: { job_id: 'job-1' },
    held: true,
  });
  expect(jobs[0]?.paused).toBe(true);
  const row = { id: 'job-1', state: 'running', pause_requested: true, paused: true };
  expect(reduceJobs([], { type: 'listed', rows: [row] })[0]?.paused).toBe(true);
});

test('cancelling marks the card so it says it is stopping', () => {
  const jobs = reduceJobs(reduceJobs([], started('job-1', 'sess-a')), { type: 'cancelling', id: 'job-1' });
  expect(jobs[0]?.cancelRequested).toBe(true);
});
