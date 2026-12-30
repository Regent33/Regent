import { expect, test } from 'bun:test';
import { answerAside, sideQuestion } from './sideQuestion';

test('only an exact /btw routes to the side channel', () => {
  expect(sideQuestion('/BTW  are we there? ')).toBe('are we there?');
  expect(sideQuestion('/btw')).toBe('');
  expect(sideQuestion('/btw2 x')).toBeUndefined();
  expect(sideQuestion('ask /btw')).toBeUndefined();
});

test('side questions use the active session without stopping or submitting a turn', async () => {
  const calls: unknown[] = [];
  const answer = await answerAside('What changed?', async () => ({ ok: true, id: 'live' }),
    async (method, params) => {
      calls.push([method, params]);
      return { answer: 'Files changed' };
    });
  expect(calls).toEqual([['session.aside', { session_id: 'live', text: 'What changed?' }]]);
  expect(answer).toBe('Files changed');
});

test('invalid questions never start a session and failures stay local', async () => {
  let opens = 0;
  const open = async () => { opens++; return { ok: false as const, error: 'offline' }; };
  expect(await answerAside('', open)).toContain('/btw');
  expect(await answerAside('x'.repeat(2001), open)).toContain('2,001');
  expect(opens).toBe(0);
  expect(await answerAside('Hello?', open)).toBe('offline');
});
