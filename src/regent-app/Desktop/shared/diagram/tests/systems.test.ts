import { expect, test } from 'bun:test';
import { chained, fingerprint, heaped, lock, remember, share, wordTree } from '../systems';

test('a processor in turns, first come, and shortest first', () => {
  const jobs = [{ name: 'A', time: 5, from: 0 }, { name: 'B', time: 3, from: 1 }, { name: 'C', time: 1, from: 2 }];
  const say = (rule: 'turns' | 'first' | 'shortest') => share(jobs, rule, 2).runs.map((r) => `${jobs[r.job].name}${r.from}-${r.to}`).join(' ');
  expect(say('first')).toBe('A0-5 B5-8 C8-9');
  expect(say('shortest')).toBe('A0-5 C5-6 B6-9');
  expect(say('turns')).toBe('A0-2 B2-4 C4-5 A5-7 B7-8 A8-9');
  expect(share(jobs, 'turns', 2).waited).toEqual([4, 4, 2]);
  // Nobody there for a while.
  expect(share([{ name: 'A', time: 1, from: 0 }, { name: 'B', time: 1, from: 9 }], 'turns', 1).runs).toEqual([{ job: 0, from: 0, to: 1 }, { job: 1, from: 9, to: 10 }]);
});

test('what was used last stays longest', () => {
  const asks = ['A', 'B', 'C', 'A', 'D', 'B'];
  expect(remember(asks, 3, 'used').map((s) => s.hit)).toEqual([false, false, false, true, false, false]);
  expect(remember(asks, 3, 'used')[4].held).toEqual(['C', 'A', 'D']);
  expect(remember(asks, 3, 'came')[4].held).toEqual(['B', 'C', 'D']);
  expect(remember(asks, 3, 'came')[5].hit).toBe(true);
});

test('words share their beginnings', () => {
  const t = wordTree(['car', 'cat', 'cart']);
  expect(t.next).toHaveLength(1);
  expect(t.next[0].next[0].next.map((l) => l.letter)).toEqual(['r', 't']);
  expect(t.next[0].next[0].next[0]).toMatchObject({ ends: true, next: [{ letter: 't', ends: true }] });
});

test('in a heap everyone stands before those below', () => {
  const h = heaped([9, 4, 7, 1, 8, 2], 'min');
  expect(h[0]).toBe(1);
  h.forEach((v, i) => { if (i > 0) expect(v).toBeGreaterThanOrEqual(h[(i - 1) >> 1]); });
  expect(heaped([9, 4, 12], 'max')[0]).toBe(12);
});

test('RSA: the textbook example, and back again', () => {
  // 61 and 53 with 17 is in every textbook; the smallest open key here is 7.
  const k = lock(61, 53, 65)!;
  expect([k.n, k.open, (k.own * k.open) % 3120]).toEqual([3233, 7, 1]);
  expect(k.back).toBe(65);
  expect(k.locked === 65).toBe(false);
  for (const [p, q, m] of [[4, 5, 1], [7, 7, 1], [3, 5, 99]]) expect(lock(p, q, m)).toBeUndefined();
});

test('one changed block breaks all that follow, and none before', () => {
  expect(chained(['a', 'b', 'c']).every((b) => b.fits)).toBe(true);
  expect(chained(['a', 'b', 'c', 'd'], { at: 1, to: 'x' }).map((b) => b.fits)).toEqual([true, true, false, false]);
  expect(fingerprint('a') === fingerprint('b')).toBe(false);
});
