import { expect, test } from 'bun:test';
import { type CronJobRow, nameFrom, readJobs, reasonOf, standing } from './job';

test('a job is read with what came of its last run', () => {
  const [job, ...rest] = readJobs([
    {
      id: 'job_1', name: 'News', prompt: 'Send me the news.', enabled: true, schedule: 'daily 07:30', target: null,
      next_run_at: 2000, last_run_at: 1000,
      last_run: { id: 'r1', state: 'failed', error: 'HTTP 402', started_at: 1000, ended_at: 1004 },
    },
    { name: 'no id' },
    null,
  ]);
  expect(rest).toEqual([]);
  expect(job).toEqual({
    id: 'job_1', name: 'News', prompt: 'Send me the news.', enabled: true, schedule: 'daily 07:30', target: undefined,
    nextRunAt: 2000, lastRunAt: 1000, lastRun: { id: 'r1', state: 'failed', error: 'HTTP 402', at: 1004 },
  });
  // An engine from before that says neither.
  expect(readJobs([{ id: 'a', name: 'b', enabled: false, last_run_at: null }])[0]).toMatchObject({ lastRunAt: undefined, lastRun: undefined });
  expect(readJobs({})).toEqual([]);
});

test('where a job stands', () => {
  const now = 10_000;
  const job = (more: Partial<CronJobRow>): CronJobRow => ({ id: 'a', name: 'b', prompt: '', enabled: true, nextRunAt: now + 60, ...more });
  const run = (state: 'running' | 'done') => ({ id: 'r', state, at: now });
  expect(standing(job({}), now)).toBe('planned');
  expect(standing(job({ lastRun: run('done') }), now)).toBe('planned');
  expect(standing(job({ nextRunAt: now - 5 }), now)).toBe('starting');
  expect(standing(job({ nextRunAt: now - 5, lastRun: run('running') }), now)).toBe('running');
  // Nobody has come for it in a long time: Telegram is off, say.
  expect(standing(job({ nextRunAt: now - 3600 }), now)).toBe('late');
  expect(standing(job({ enabled: false }), now)).toBe('off');
  expect(standing(job({ enabled: false, schedule: '@9000' }), now)).toBe('over');
  expect(standing(job({ enabled: false, schedule: '@11000' }), now)).toBe('off');
});

test('a name comes from what is asked', () => {
  expect(nameFrom('send me the news about space, in five lines.')).toBe('Send me the news about space');
  expect(nameFrom('Look at my mail. Then write a summary.')).toBe('Look at my mail');
  expect(nameFrom('\n  Tidy up the Downloads folder\nand say what you did')).toBe('Tidy up the Downloads folder');
  expect(nameFrom('Compare the prices of every flight from Manila to Tokyo')).toBe('Compare the prices of every flight from');
  expect(nameFrom('Is version 1.5 out?')).toBe('Is version 1.5 out');
  expect(nameFrom('每天早上告诉我天气。谢谢')).toBe('每天早上告诉我天气');
  expect(nameFrom('a'.repeat(90))).toBe(`A${'a'.repeat(39)}`);
  expect(nameFrom('  ')).toBe('');
});

test('the usual reasons are known', () => {
  const failed = (error: string) => reasonOf({ id: 'r', state: 'failed', error, at: 0 });
  expect(failed('job run failed: provider error: HTTP 402: This request requires more credits')).toBe('credit');
  expect(failed('HTTP 401 Unauthorized')).toBe('key');
  expect(failed('HTTP 429: slow down')).toBe('busy');
  expect(failed('API error (HTTP 503): {}')).toBe('fault');
  expect(failed('job run failed: exceeded its 180s deadline and was stopped')).toBe('slow');
  expect(failed('error sending request for url (https://x)')).toBe('offline');
  expect(failed('read 4029 rows')).toBeUndefined();
  expect(reasonOf({ id: 'r', state: 'timed_out', at: 0 })).toBe('slow');
  expect(reasonOf({ id: 'r', state: 'stopped', at: 0 })).toBe('closed');
});
