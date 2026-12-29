import { expect, test } from 'bun:test';
import { renderToStaticMarkup } from 'react-dom/server';
import { type JobView, reduceJobs } from '@/features/jobs/domain/jobs';
import { JobCard } from '@/features/jobs/presentation/JobCard';

const job: JobView = {
  id: 'job-1',
  label: 'check the site',
  state: 'running',
  step: 3,
  createdAt: 0,
  cancelRequested: false,
  pauseRequested: false,
  paused: false,
};
const card = (over: Partial<JobView>) => renderToStaticMarkup(<JobCard job={{ ...job, ...over }} />);

test('a running job can be told something and paused', () => {
  const html = card({});
  expect(html).toContain('aria-label="Tell it something: check the site"');
  expect(html).toContain('aria-label="Pause the job: check the site"');
  expect(html).toContain('3 steps');
});

// "Paused" only once it holds still: until then its step still runs.
test('a pause says what is true at each point, and offers Resume', () => {
  const pausing = card({ pauseRequested: true });
  expect(pausing).toContain('Pausing after this step');
  expect(pausing).toContain('aria-label="Resume the job: check the site"');
  expect(pausing).toContain('animate-spin');
  const paused = card({ pauseRequested: true, paused: true });
  expect(paused).toContain('>Paused<');
  expect(paused).not.toContain('animate-spin');
});

test('what a job asks stands on its card, with a yes and a no', () => {
  const jobs = reduceJobs([], { type: 'listed', rows: [{
    id: 'job-1', label: 'tidy up', state: 'running', created_at: 0,
    asks: { session_id: 'sess_job', card: 'c-1', tool: 'blender__look', action: '{"view":"top"}', reason: 'It may change data.' },
  }] });
  const html = renderToStaticMarkup(<JobCard job={jobs[0]!} />);
  for (const text of ['Needs your answer', 'blender look', 'It may change data.', '>Approve<', '>Deny<']) expect(html).toContain(text);
  expect(card({})).not.toContain('Needs your answer');
});
