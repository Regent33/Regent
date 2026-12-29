import { afterEach, beforeEach, expect, test } from 'bun:test';
import { startCallLoop } from '@/features/butler/data/callLoop';
import type { CallSinks, PlaybackSink } from '@/features/butler/data/callTypes';
import { applyMic } from './useButlerMic';
import { fetchCallToken } from '../data/speechClient';

// The voice server has shown that it is Regent's own.
beforeEach(async () => { await fetchCallToken(async () => 'proven'); });

const realFetch = globalThis.fetch;
afterEach(() => { globalThis.fetch = realFetch; });

// With a card up in Butler, opening Everywhere ended Butler's turn: Yes still
// ran the action, but its reply was never shown or spoken (live, 2026-12-22).
test('lending the mic to Everywhere silences Butler without losing its reply', async () => {
  const pending = Promise.withResolvers<Response>();
  let signal: AbortSignal | null | undefined;
  globalThis.fetch = (async (url: unknown, init?: RequestInit) => {
    if (!String(url).includes('/call/text')) return new Response('');
    signal = init?.signal;
    return pending.promise;
  }) as typeof fetch;
  const replies: string[] = [];
  const phases: string[] = [];
  const sinks = {
    setPhase: (p) => phases.push(p), setHeard() {}, setReply: (r) => replies.push(r), setFiller() {},
    setError() {}, setQuestion() {}, waitForVisual: async () => {}, finalizeVisual: async () => {},
  } as CallSinks;
  const proc = { connect() {}, disconnect() {} };
  const loop = startCallLoop(
    { sampleRate: 16_000, createScriptProcessor: () => proc } as unknown as AudioContext,
    { connect() {}, disconnect() {} } as unknown as MediaStreamAudioSourceNode,
    {} as AnalyserNode,
    { node: { fftSize: 32 }, duck() {}, out: {}, ctx: {} } as unknown as PlaybackSink,
    sinks,
  );
  const track = { enabled: true };
  const quiet: boolean[] = [];
  const call = { loop, track, setQuiet: (on: boolean) => quiet.push(on) };
  try {
    loop.submitText('run it');
    await new Promise((r) => setTimeout(r, 5));
    applyMic(call, { muted: false, borrowed: true });
    expect(track.enabled).toBe(false);
    expect(quiet.at(-1)).toBe(true);
    expect(signal?.aborted).toBe(false);
    pending.resolve(new Response('{"reply":"The action ran."}\n'));
    await new Promise((r) => setTimeout(r, 20));
    expect(replies).toContain('The action ran.');
    expect(phases.at(-1)).toBe('listening');
    applyMic(call, { muted: false, borrowed: false });
    expect(track.enabled).toBe(true);
    expect(quiet.at(-1)).toBe(false);
  } finally {
    loop.dispose();
  }
});

test('a mic the caller muted stays muted after Everywhere, and never silences Butler', () => {
  const track = { enabled: true };
  const quiet: boolean[] = [];
  applyMic({ loop: null, track, setQuiet: (on) => quiet.push(on) }, { muted: true, borrowed: false });
  expect(track.enabled).toBe(false);
  expect(quiet).toEqual([false]);
});
