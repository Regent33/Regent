import { describe, expect, test } from 'bun:test';
import { type Recording, holdMic, lastWord } from './record';

const fakeRecording = () => {
  const heard = { frames: [], sampleRate: 48_000 };
  const rec = { stopped: 0, level: () => 0.1, stop: () => ((rec.stopped += 1), heard), end: async () => rec.stop() };
  return rec as Recording & { stopped: number };
};
/** A mic that opens when told to. */
const slowMic = () => {
  let arrive: (r: Recording) => void = () => undefined;
  let fail: (e: Error) => void = () => undefined;
  const open = () => new Promise<Recording>((r, f) => ((arrive = r), (fail = f)));
  return { open, arrive: (r: Recording) => arrive(r), fail: (e: Error) => fail(e) };
};

describe('the push-to-talk mic', () => {
  test('records the hold under way, and hands it over once', async () => {
    const m = slowMic();
    const mic = holdMic(m.open);
    const rec = fakeRecording();
    const started = mic.start();
    m.arrive(rec);
    expect(await started).toBe(true);
    expect(mic.on()).toBe(true);
    expect(mic.stop()?.sampleRate).toBe(48_000);
    expect(mic.on()).toBe(false);
    expect(mic.stop()).toBeUndefined();
  });

  test('let go or Esc while it opened: the late mic is stopped, not kept on (2026-10-20)', async () => {
    const m = slowMic();
    const mic = holdMic(m.open);
    const rec = fakeRecording();
    const started = mic.start();
    expect(mic.stop()).toBeUndefined(); // nothing heard yet
    m.arrive(rec);
    expect(await started).toBe(false);
    expect(rec.stopped).toBe(1);
    expect(mic.on()).toBe(false);
  });

  test('a mic that fails after its hold ended says nothing', async () => {
    const m = slowMic();
    const mic = holdMic(m.open);
    const started = mic.start();
    mic.stop();
    m.fail(new Error('no mic'));
    expect(await started).toBe(false);
    const live = slowMic();
    const again = holdMic(live.open);
    const now = again.start();
    live.fail(new Error('no mic'));
    expect(await now.then(() => 'opened', (e: Error) => e.message)).toBe('no mic'); // the hold under way hears why
  });

  // Waiting to be sure of the keys, then for the mic, cost a fast speaker the
  // first half second (2026-12-26).
  test('it records from the press, and the hold takes that recording over', async () => {
    let opened = 0;
    const rec = fakeRecording();
    const mic = holdMic(async () => ((opened += 1), rec));
    mic.ready();
    mic.ready();
    expect(opened).toBe(1);
    expect(mic.on()).toBe(false);
    expect(await mic.start()).toBe(true);
    expect(opened).toBe(1);
    expect((await mic.finish())?.sampleRate).toBe(48_000);
    expect(rec.stopped).toBe(1);
    expect(mic.on()).toBe(false);
    expect(await mic.finish()).toBeUndefined();
  });

  test('a shortcut after all: what was recorded is dropped, late mic included', async () => {
    const m = slowMic();
    const mic = holdMic(m.open);
    const rec = fakeRecording();
    mic.ready();
    mic.stop();
    m.arrive(rec);
    await Promise.resolve();
    await Promise.resolve();
    expect(rec.stopped).toBe(1);
  });
});

describe('the end of a hold', () => {
  const block = (level: number) => new Float32Array(2048).fill(level); // 43 ms at 48 kHz
  test('the word still being said is heard to its end, and silence is not waited for', () => {
    const cut = (levels: number[]) => {
      let n = 0;
      const done = lastWord(48_000);
      while (n < levels.length && !done(block(levels[n]), levels[n] < 0.01)) n += 1;
      return n + 1;
    };
    expect(cut([0, 0, 0])).toBe(1);
    expect(cut([0.1, 0.1, 0, 0])).toBe(3);
    expect(cut(Array(20).fill(0.1))).toBe(5); // 0.2 s at most
  });
});
