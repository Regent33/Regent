import { afterEach, expect, test } from 'bun:test';
import type { WakeEvents } from '@/features/companion/data/wakeFrames';
import type { AnywhereStatus } from '@/shared/infrastructure/voice/anywhere';
import { type WakeWatch, wakeWatch } from './wakeWatch';

const ON: AnywhereStatus = { enabled: true, consent: 'allowed', wake: true };
const settle = () => new Promise((resolve) => setTimeout(resolve, 5));
let watch: WakeWatch | undefined;
afterEach(() => watch?.stop());

async function start(saved: AnywhereStatus, more: { mayWake?: boolean; micOpen?: boolean; engine?: boolean } = {}) {
  const seen = { open: 0, pills: 0 };
  let events: WakeEvents | undefined;
  let changed: (next: AnywhereStatus) => void = () => undefined;
  let micOpened: () => void = () => undefined;
  watch = wakeWatch({
    read: async () => saved,
    watch: (cb) => {
      changed = cb;
      return () => undefined;
    },
    mics: (cb) => {
      micOpened = cb;
      return { any: async () => more.micOpen === true, stop: () => undefined };
    },
    mayWake: async () => more.mayWake !== false,
    engine: async () => more.engine !== false,
    ear: async (on) => {
      events = on;
      seen.open += 1;
      return { level: () => 0.1, stop: () => { seen.open -= 1; } };
    },
    open: async () => {
      seen.pills += 1;
      return true;
    },
  });
  await settle();
  return { seen, w: watch, say: () => events!, save: (next: AnywhereStatus) => changed(next), micOpened: () => micOpened() };
}

test('it opens the microphone only when turned on, agreed to, and free', async () => {
  expect((await start(ON)).seen.open).toBe(1);
  for (const off of [{ wake: false }, { enabled: false }, { consent: null }, { consent: 'declined' as const }]) {
    expect((await start({ ...ON, ...off })).seen.open).toBe(0);
  }
  expect((await start(ON, { micOpen: true })).seen.open).toBe(0);
  expect((await start(ON, { mayWake: false })).seen.open).toBe(0);
  expect((await start(ON, { engine: false })).seen.open).toBe(0);
});

test('turning it off, a call, or any other microphone closes it at once', async () => {
  const off = await start(ON);
  off.save({ ...ON, wake: false });
  expect(off.seen.open).toBe(0);
  const call = await start(ON);
  call.w.inCall(true);
  expect(call.seen.open).toBe(0);
  const dictation = await start(ON);
  dictation.micOpened();
  expect(dictation.seen.open).toBe(0);
});

test('the phrase opens the pill, keeps listening for the request, then lets go', async () => {
  const { seen, w, say } = await start(ON);
  say().wake();
  w.inCall(true);
  const said = w.request();
  expect(seen).toEqual({ open: 1, pills: 1 });
  const asked = { frames: [new Float32Array(8)], rate: 48000 };
  say().request(asked);
  expect(await said).toBe(asked);
  expect(seen.open).toBe(0);
});

test('Esc before they finish calls it off', async () => {
  const { seen, w, say } = await start(ON);
  say().wake();
  w.inCall(true);
  const said = w.request();
  w.drop();
  expect(await said).toBeNull();
  expect(seen.open).toBe(0);
});

test('switched off while they are still talking, it closes too', async () => {
  const { seen, w, say, save } = await start(ON);
  say().wake();
  w.inCall(true);
  save({ ...ON, wake: false });
  expect(seen.open).toBe(0);
  expect(await w.request()).toBeNull();
});

test('an answer that comes after a call opened starts nothing', async () => {
  const { seen, w, say } = await start(ON);
  const late = say();
  w.inCall(true);
  late.wake();
  await settle();
  expect(seen.pills).toBe(0);
});
