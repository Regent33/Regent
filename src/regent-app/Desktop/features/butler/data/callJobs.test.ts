// The owner heard that a job had stopped a quarter of an hour later, and only
// because they spoke first (2026-12-29).
import { expect, test } from 'bun:test';
import { CALL_NEWS, splitPromptDecorations } from '@/shared/kernel/promptDecorations';
import { type CallJob, jobWatcher, toJobs } from './callJobs';

const job = (over: Partial<CallJob> = {}): CallJob =>
  ({ id: 'j', label: 'The tower', state: 'running', step: 3, doing: 'blender__look', question: null, ...over });

function watch(open = true) {
  const seen = { open, free: true, jobs: [] as CallJob[], asked: 0, shown: [] as (readonly CallJob[])[], told: [] as string[], away: [] as CallJob[] };
  const look = jobWatcher({
    open: () => seen.open,
    onJobs: (jobs) => seen.shown.push(jobs),
    tell: (text) => (seen.free ? seen.told.push(text) > 0 : false),
    away: (gone) => seen.away.push(gone),
  }, async () => { seen.asked += 1; return seen.jobs; });
  return { seen, look };
}

test('a running job is shown with each look, and its end is said once', async () => {
  const { seen, look } = watch();
  seen.jobs = [job()];
  await look();
  expect(seen.shown.at(-1)).toEqual([job()]);
  seen.jobs = [job({ state: 'failed' })];
  seen.free = false; // they are talking
  await look();
  expect([seen.told.length, seen.shown.at(-1)]).toEqual([0, []]);
  seen.free = true;
  await look();
  expect(seen.told).toEqual([CALL_NEWS]);
  // The turn failed, so the engine still lists it: once more, then no longer.
  for (let i = 0; i < 4; i++) await look();
  expect(seen.told).toHaveLength(2);
});

test('after the call its news and its question go to the desktop, once each', async () => {
  const { seen, look } = watch();
  seen.jobs = [job()];
  await look();
  seen.open = false;
  const question = { id: 'approve-1', questions: [] } as unknown as CallJob['question'];
  seen.jobs = [job({ question })];
  await look();
  await look();
  expect(seen.away.map((j) => j.state)).toEqual(['running']);
  seen.jobs = [job({ state: 'inconclusive' })];
  await look();
  await look();
  expect(seen.away.map((j) => j.state)).toEqual(['running', 'inconclusive']);
  expect(seen.told).toEqual([]);
});

test('without a call and without a job nothing is asked', async () => {
  const { seen, look } = watch(false);
  await look();
  expect(seen.asked).toBe(0);
});

test('what the server says is checked, and an older one has no jobs', () => {
  expect(toJobs({ jobs: [{ id: 'j', label: 'The tower', state: 'running', step: 3, doing: 'blender__look', question: null }, { label: 'x' }, null] })).toEqual([job()]);
  expect(toJobs({ error: 'not found' })).toEqual([]);
});

test('nobody said these words, so a chat never shows them as the owner\'s', () => {
  const stored = `[System note — background job update, not yet seen:\n- FAILED: The tower\n]\n\n${CALL_NEWS}`;
  expect(splitPromptDecorations(stored).text).toBe('');
});
