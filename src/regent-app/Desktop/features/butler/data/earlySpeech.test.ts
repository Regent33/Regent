import { expect, test } from 'bun:test';
import { earlySpeech } from './earlySpeech';

test('a single local preview during the pause leaves the final frames intact', () => {
  const slices: Float32Array[][] = [];
  const observe = earlySpeech(undefined, async (frames) => { slices.push(frames); return null; });
  const frames: Float32Array[] = [];
  const feed = (n: number, level: number) => {
    for (let i = 0; i < n; i++) {
      frames.push(new Float32Array(1600).fill(level));
      observe(frames, 16000, level);
    }
  };
  feed(10, 0);
  feed(4, 0.03);
  feed(1, 0);
  expect(slices).toHaveLength(0);
  feed(6, 0);
  feed(5, 0.004);
  expect(slices).toHaveLength(1);
  expect(slices[0]).toHaveLength(16);
  expect(frames).toHaveLength(26);
});

test('a live call has its line opened once while they talk, and nothing transcribed early', async () => {
  const {forgetCallToken, requestCallSession} = await import('./speechClient');
  forgetCallToken();
  const [realFetch, asked] = [globalThis.fetch, [] as string[]];
  globalThis.fetch = (async (url: unknown) => {
    asked.push(String(url));
    return new Response(null, { status: 204 });
  }) as typeof fetch;
  try {
    await requestCallSession('fixture', (async () =>
      Response.json({session_id:'live-session',live_model:'gemini-live-1'})) as typeof fetch);
    let posts = 0;
    const observe = earlySpeech(undefined, async () => { posts++; return null; });
    const frames: Float32Array[] = [];
    for (const level of [0.04,0.04,0.04,0,0,0]) {
      frames.push(new Float32Array(4096).fill(level));
      observe(frames,48000,level);
    }
    expect(posts).toBe(0);
    await new Promise((resolve) => setTimeout(resolve, 5));
    expect(asked).toHaveLength(1);
    expect(asked[0]).toContain('/call/live/ready?model=gemini-live-1');
  } finally { forgetCallToken(); globalThis.fetch = realFetch; }
});

test('normal speech can use the first two quiet frames without shortening the utterance', () => {
  let count=0;
  const capture=earlySpeech(undefined, async () => {count++; return null;});
  const frames:Float32Array[]=[];
  for (const level of [...Array(12).fill(.04),0,0]) {
    frames.push(new Float32Array(2048).fill(level));
    capture(frames,48000,level);
  }
  expect(count).toBe(1);
  expect(frames.length).toBe(14);
});

/** A listener on this computer that answers at once, and what it was sent. */
function call(answers: { complete: boolean; again: boolean; more?: boolean }[]) {
  const sent: number[] = [];
  const early = earlySpeech(undefined, async (frames) => {
    sent.push(frames.length);
    return answers[Math.min(sent.length, answers.length) - 1];
  });
  const frames: Float32Array[] = [];
  /** `n` frames of 40 ms at one level, each one's answer in before the next. */
  const feed = async (n: number, level: number) => {
    for (let i = 0; i < n; i++) {
      frames.push(new Float32Array(1920).fill(level));
      early(frames, 48000, level);
      await Promise.resolve();
      await Promise.resolve();
      await Promise.resolve();
    }
  };
  return { early, frames, feed, sent };
}

test('a quick listener hears along while they talk, and a slow one only at a pause', async () => {
  const slow = call([{ complete: false, again: false }]);
  await slow.feed(40, 0.04);
  expect(slow.sent).toEqual([]);
  await slow.feed(5, 0);
  expect(slow.sent).toEqual([42]);

  const quick = call([{ complete: false, again: true }]);
  await quick.feed(12, 0.04);
  await quick.feed(5, 0);
  expect(quick.sent).toEqual([14]); // the pause taught it that this one is quick
  await quick.feed(20, 0.04);
  expect(quick.sent.length).toBeGreaterThan(2);
  const gaps = quick.sent.slice(2).map((n, i) => n - quick.sent[i + 1]);
  expect(Math.min(...gaps)).toBeGreaterThanOrEqual(7); // 0.28 s apart
});

// Regent Everywhere has a new listener for each hold of the keys.
test('a computer found to be quick is still quick for the next recording', async () => {
  const first = call([{ complete: false, again: true }]);
  await first.feed(12, 0.04);
  await first.feed(5, 0);
  const next = call([{ complete: false, again: false }]);
  await next.feed(30, 0.04);
  expect(next.sent).toEqual([15]); // 0.6 s in, and then it had become slow
});

test('how it sounds counts only while nothing more was said', async () => {
  const c = call([{ complete: true, again: true }]);
  await c.feed(12, 0.04);
  expect(c.early.said(c.frames)).toBe('unknown');
  await c.feed(3, 0);
  expect(c.early.said(c.frames)).toBe('whole');
  await c.feed(1, 0.04); // they go on
  expect(c.early.said(c.frames)).toBe('unknown');
  expect(c.early.said([])).toBe('unknown'); // another recording
  for (const [more, sounds] of [[true, 'more'], [false, 'some'], [undefined, 'some']] as const) {
    const half = call([{ complete: false, again: true, more }]);
    await half.feed(12, 0.04);
    await half.feed(3, 0);
    expect(half.early.said(half.frames)).toBe(sounds);
  }
});

/** This computer is found to be slow again, whatever a test before it taught. */
async function slow() {
  const c = call([{ complete: false, again: false }]);
  await c.feed(12, 0.04);
  await c.feed(5, 0);
}

// Few rooms are as still as 0.001: the pause was never seen, and the turn was
// heard from the start again (9 of 13 real ones, 2026-12-26).
test('a pause is found in a room that hums', async () => {
  await slow();
  for (const hum of [0.0015, 0.003, 0.005]) {
    const c = call([{ complete: true, again: false }]);
    await c.feed(4, hum);
    await c.feed(20, 0.06);
    await c.feed(2, hum);
    expect(c.sent).toEqual([26]);
    await c.feed(3, hum);
    expect(c.sent).toEqual([26]);
    expect(c.early.said(c.frames)).toBe('whole'); // the hum is no more speech
    await c.feed(1, 0.02); // a softer word
    expect(c.early.said(c.frames)).toBe('unknown');
  }
});

test('a steady voice is no pause', async () => {
  await slow();
  const c = call([{ complete: true, again: false }]);
  await c.feed(30, 0.05);
  await c.feed(10, 0.04);
  expect(c.sent).toEqual([]);
});
