import { expect, test } from 'bun:test';
import { type Verdict, wakeFrames } from './wakeFrames';

const RATE = 48_000;
const SIZE = 2048;
/** Voice-like: a low tone whose loudness moves. */
const voice = (i: number) => {
  const loud = 0.08 + 0.05 * Math.sin(i * 1.7);
  return Float32Array.from({ length: SIZE }, (_, n) => loud * Math.sin((2 * Math.PI * 180 * (i * SIZE + n)) / RATE));
};
const hush = () => new Float32Array(SIZE);
const settle = async () => { for (let n = 0; n < 8; n += 1) await null; };
const NO: Verdict = { wake: false, again: false, rest: '' };

/** Plays seconds of voice and quiet; each look gets the next verdict. */
async function play(verdicts: Array<Verdict | 'down'>, ...parts: Array<[voiced: boolean, seconds: number]>) {
  const log: string[] = [];
  const ear = wakeFrames(RATE, async (frames, _rate, done) => {
    const seconds = (frames.length * SIZE) / RATE;
    log.push(`${done ? 'whole' : 'start'} ${seconds < 1.6 ? 'short' : 'long'}`);
    const verdict = verdicts.shift() ?? NO;
    if (verdict === 'down') throw new Error('down');
    return verdict;
  }, {
    wake: () => log.push('wake'),
    request: (rest) => log.push(`request "${rest}"`),
    trouble: () => log.push('trouble'),
  });
  let i = 0;
  for (const [voiced, seconds] of parts) {
    for (let n = 0; n < (seconds * RATE) / SIZE; n += 1) {
      ear.push(voiced ? voice(i++) : hush());
      await settle();
    }
  }
  await settle();
  return log;
}

test('quiet, and a short click, ask nothing', async () => {
  expect(await play([], [false, 5])).toEqual([]);
  expect(await play([], [false, 1], [true, 0.08], [false, 3])).toEqual([]);
});

test('talk about something else is looked at once, however long it goes on', async () => {
  expect(await play([NO], [false, 1], [true, 12], [false, 2])).toEqual(['start short']);
});

test('it opens while they are still talking, then hands over the request', async () => {
  const heard = { wake: true, again: false, rest: 'what' };
  const whole = { wake: true, again: false, rest: 'what time is it' };
  expect(await play([heard, whole], [false, 1], [true, 3], [false, 2])).toEqual([
    'start short', 'wake', 'whole long', 'request "what time is it"',
  ]);
});

test('only the phrase, said quickly, opens with nothing asked', async () => {
  const heard = { wake: true, again: false, rest: '' };
  const log = await play([{ ...NO, again: true }, heard], [false, 1], [true, 0.7], [false, 2]);
  expect(log.slice(-2)).toEqual(['wake', 'request ""']);
});

test('it stops asking after a few looks that could still become the phrase', async () => {
  const maybe = { ...NO, again: true };
  const log = await play([maybe, maybe, maybe, maybe, maybe], [false, 1], [true, 8], [false, 2]);
  expect(log.filter((line) => line.startsWith('start'))).toHaveLength(3);
  expect(log).not.toContain('wake');
});

test('a recognizer that is down opens nothing', async () => {
  expect(await play(['down'], [false, 1], [true, 3], [false, 2])).toEqual(['start short', 'trouble']);
});
