import { expect, test } from 'bun:test';
import { advance, applyFrameMessage, createSeeker, readFrameMessage } from './previewClock';

const noReload = () => {};

test('a seek error never freezes the scrub bar', () => {
  const sent: unknown[] = [];
  const seeker = createSeeker((m) => sent.push(m), noReload);
  seeker.seek(100);
  seeker.seek(900); // held while the first one paints
  expect(sent).toHaveLength(1);
  // The page threw instead of painting: the hold is released and the latest
  // wanted time goes out, and the problem is passed on to be shown.
  expect(applyFrameMessage({ kind: 'error', message: 'boom' }, seeker, 100)).toEqual({ problem: 'boom' });
  expect(sent.at(-1)).toEqual({ regent: 'seek', ms: 900 });
  // And a later seek is sent straight away, not held behind a seek that never answered.
  seeker.painted();
  seeker.seek(1500);
  expect(sent.at(-1)).toEqual({ regent: 'seek', ms: 1500 });
});

/** A seeker whose page has been shown up to `ms`, and what it sent and reloaded since. */
function seekerAt(ms: number) {
  const log = { sent: [] as unknown[], reloads: 0 };
  const seeker = createSeeker((m) => log.sent.push(m), () => log.reloads++);
  applyFrameMessage({ kind: 'ready', screens: [] }, seeker, 0);
  seeker.painted();
  seeker.seek(ms);
  seeker.painted();
  log.sent.length = 0;
  return { seeker, log };
}

test('a backward seek reloads the page once, then seeks forward to the target', () => {
  const { seeker, log } = seekerAt(8000);
  // 2 s is behind the page's clock. A timeout that toggled a style or a
  // run-once flag cannot be undone in place, so the page starts over.
  seeker.seek(2000);
  expect(log).toEqual({ sent: [], reloads: 1 });
  // The fresh page (clock at 0) says it is ready: one seek, straight to 2 s.
  applyFrameMessage({ kind: 'ready', screens: [] }, seeker, 2000);
  expect(log).toEqual({ sent: [{ regent: 'seek', ms: 2000 }], reloads: 1 });
  // From there on, forward is a plain seek again.
  seeker.painted();
  seeker.seek(3000);
  expect(log).toEqual({ sent: [{ regent: 'seek', ms: 2000 }, { regent: 'seek', ms: 3000 }], reloads: 1 });
});

test('a forward seek never reloads', () => {
  const { seeker, log } = seekerAt(1000);
  for (const ms of [1000, 5000, 5010, 179_990]) {
    seeker.seek(ms);
    seeker.painted();
  }
  expect(log.reloads).toBe(0);
  expect(log.sent).toHaveLength(4);
});

test('a drag back coalesces: one reload in flight, and the settled time is the one seek', () => {
  const { seeker, log } = seekerAt(8000);
  for (const ms of [7000, 6000, 5000, 4000]) seeker.seek(ms);
  expect(log).toEqual({ sent: [], reloads: 1 });
  // A late answer from the page that is going away changes nothing.
  seeker.painted();
  applyFrameMessage({ kind: 'error', message: 'late' }, seeker, 4000);
  expect(log).toEqual({ sent: [], reloads: 1 });
  applyFrameMessage({ kind: 'ready', screens: [] }, seeker, 4000);
  expect(log).toEqual({ sent: [{ regent: 'seek', ms: 4000 }], reloads: 1 });
});

test('play wrapping to 0 takes the same path: the page replays from a fresh start', () => {
  const { seeker, log } = seekerAt(7950);
  const step = advance(7950, 100, 8000, true);
  seeker.seek(step.ms);
  expect(log).toEqual({ sent: [], reloads: 1 });
  applyFrameMessage({ kind: 'ready', screens: [] }, seeker, step.ms);
  expect(log.sent).toEqual([{ regent: 'seek', ms: 50 }]);
});

test('a frame that is ready gets the current time, and a seeked frame frees the next seek', () => {
  const sent: unknown[] = [];
  const seeker = createSeeker((m) => sent.push(m), noReload);
  expect(applyFrameMessage({ kind: 'ready', screens: ['Home'] }, seeker, 700)).toEqual({ screens: ['Home'] });
  expect(sent).toEqual([{ regent: 'seek', ms: 700 }]);
  seeker.seek(800);
  expect(applyFrameMessage({ kind: 'seeked' }, seeker, 800)).toEqual({});
  // A prototype's own link moves the row of screens along.
  expect(applyFrameMessage({ kind: 'at', screen: 'Cart' }, seeker, 800)).toEqual({ screen: 'Cart' });
  expect(sent.at(-1)).toEqual({ regent: 'seek', ms: 800 });
});

test('scrub_sends_seek_messages', () => {
  const sent: unknown[] = [];
  const seeker = createSeeker((m) => sent.push(m), noReload);
  seeker.seek(0);
  expect(sent).toEqual([{ regent: 'seek', ms: 0 }]);
  // While one seek is painting, a drag sends nothing; only the latest is kept.
  seeker.seek(500);
  seeker.seek(900);
  expect(sent).toHaveLength(1);
  seeker.painted();
  expect(sent).toEqual([{ regent: 'seek', ms: 0 }, { regent: 'seek', ms: 900 }]);
  // Nothing newer was asked for, so the next paint sends nothing more.
  seeker.painted();
  expect(sent).toHaveLength(2);
  seeker.seek(1000);
  expect(sent.at(-1)).toEqual({ regent: 'seek', ms: 1000 });
  // A reload forgets the seek that never answered.
  seeker.reset();
  seeker.seek(10);
  expect(sent.at(-1)).toEqual({ regent: 'seek', ms: 10 });
  // A time that is not a time is never sent.
  for (const bad of [-1, Number.NaN, Number.POSITIVE_INFINITY]) seeker.seek(bad);
  expect(sent).toHaveLength(4);
});

test('playback advances by real time, loops or stops at the end', () => {
  expect(advance(0, 100, 1000, true)).toEqual({ ms: 100, ended: false });
  expect(advance(950, 100, 1000, true)).toEqual({ ms: 50, ended: false });
  expect(advance(950, 100, 1000, false)).toEqual({ ms: 1000, ended: true });
  // A long pause (a tab in the background) is not a long jump.
  expect(advance(0, 60_000, 1000, false).ms).toBeLessThanOrEqual(1000);
});

test('only the messages the frame sends are read, and its text is cut', () => {
  expect(readFrameMessage({ regent: 'seeked', ms: 12 })).toEqual({ kind: 'seeked' });
  expect(readFrameMessage({ regent: 'ready', screens: ['Home', 7, 'x'.repeat(200)] })).toEqual({
    kind: 'ready', screens: ['Home', 'x'.repeat(60)],
  });
  expect(readFrameMessage({ regent: 'error', message: 'boom' })).toEqual({ kind: 'error', message: 'boom' });
  expect(readFrameMessage({ regent: 'at', screen: 'Cart' })).toEqual({ kind: 'at', screen: 'Cart' });
  for (const junk of [null, 'ready', 5, { regent: 'steal' }, { regent: 'at' }, { regent: 1 }, {}]) {
    expect(readFrameMessage(junk)).toBeUndefined();
  }
});
