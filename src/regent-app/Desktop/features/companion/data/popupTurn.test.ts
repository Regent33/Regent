import { microphoneWarning } from './record';
import { afterEach, beforeEach, expect, test } from 'bun:test';
import { fetchCallToken, resumePlayback } from '@/features/butler/data/speechClient';
import { runTurn } from '@/features/butler/data/callTurn';
import type { PlaybackSink } from '@/features/butler/data/callTypes';
import { startCallLoop } from '@/features/butler/data/callLoop';
import { companionSinks, IDLE, type CompanionState } from '../viewmodels/companionSinks';
import { pillView } from '../domain/pillView';

// The voice server has shown that it is Regent's own.
beforeEach(async () => { await fetchCallToken(async () => 'proven'); });

const realFetch = globalThis.fetch;
afterEach(() => { globalThis.fetch = realFetch; });
function popup() {
  let state: CompanionState = IDLE;
  const owner = new AbortController();
  const sinks = companionSinks(owner, (change) => {
    state = typeof change === 'function' ? change(state) : change;
  });
  let played = 0;
  const playback = {
    node: { fftSize: 32 }, duck() {}, out: {},
    ctx: {
      state: 'running',
      decodeAudioData: async () => ({ duration: 0.01 }),
      createBufferSource: () => ({
        onended: () => {},
        connect() {}, disconnect() {},
        start() { played++; queueMicrotask(() => this.onended()); },
      }),
    },
  } as unknown as PlaybackSink;
  const run = () => runTurn([new Float32Array(4096).fill(0.1)], 16_000,
    playback, sinks, owner.signal, { src: null }, () => {}, 'Regent anywhere');
  return { run, owner, playback, sinks, state: () => state, played: () => played };
}

test('a held question reaches both the speakers and the popup even at a final line without LF', async () => {
  let wav: ArrayBuffer | undefined;
  globalThis.fetch = (async (_url: unknown, options: RequestInit) => {
    wav = options.body as ArrayBuffer;
    return new Response('{"heard":"What is this?"}\n{"reply":"A chart."}\n{"audio":"AAAA","say":"A chart."}');
  }) as typeof fetch;
  const p = popup();
  await p.run();
  expect(new TextDecoder().decode(wav?.slice(0, 4))).toBe('RIFF');
  expect(p.played()).toBe(1);
  expect(p.state().phase).toBe('following');
  expect(pillView(p.state()).body).toEqual({ kind: 'caption', text: 'A chart.' });
});

test('a dropped reply leaves thinking and explains the interruption', async () => {
  globalThis.fetch = (async () => new Response(new ReadableStream({
    start(c) { c.error(new Error('connection reset')); },
  }))) as typeof fetch;
  const p = popup();
  await p.run();
  expect(p.state().phase).toBe('following');
  expect(p.state().error).toContain('interrupted');
});

test('a voice service error survives the transition back to listening', async () => {
  globalThis.fetch = (async () => Response.json({ error: 'Model unavailable' }, { status: 503 })) as typeof fetch;
  const p = popup();
  await p.run();
  expect(p.state().error).toBe('Model unavailable');
});

test('a question heard without a reply gives a retry prompt', async () => {
  globalThis.fetch = (async () => new Response('{"heard":"Hello"}\n')) as typeof fetch;
  const p = popup();
  await p.run();
  expect(p.state().error).toContain('reply');
});

test('a completed hold keeps its turn through background noise while thinking', async () => {
  const p = popup();
  const pending = Promise.withResolvers<Response>();
  let posts = 0;
  let bytes = 0;
  globalThis.fetch = (async (_: unknown, init?: RequestInit) => {
    posts++;
    bytes = (init?.body as ArrayBuffer).byteLength;
    return posts === 1 ? pending.promise : new Response('');
  }) as typeof fetch;
  const proc = { disconnect() {}, connect() {} };
  const ctx = { sampleRate: 48000, createScriptProcessor: () => proc } as unknown as AudioContext;
  const source = { connect() {}, disconnect() {} } as unknown as MediaStreamAudioSourceNode;
  const loop = startCallLoop(ctx, source, {} as AnalyserNode, p.playback, p.sinks, { note: () => 'anywhere' });
  try {
    loop.submitAudio([new Float32Array(48000).fill(0.2)], 16_000);
    const push = (frame: Float32Array) => loop.processor.onaudioprocess?.call(loop.processor,
      { inputBuffer: { getChannelData: () => frame } } as unknown as AudioProcessingEvent);
    const background = Float32Array.from({ length: 2048 }, (_, i) => 0.3 * Math.sin(i * Math.PI / 120));
    for (let i = 0; i < 18; i++) push(background);
    for (let i = 0; i < 32; i++) push(new Float32Array(2048));
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(posts).toBe(1);
    expect(bytes).toBe(44 + 48000 * 2); // captured at 16 kHz, playback mic at 48 kHz
    pending.resolve(new Response('{"heard":"Hello"}\n{"reply":"Hi."}\n'));
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(p.state().caption).toBe('Hi.');
  } finally {
    loop.dispose();
    pending.resolve(new Response(''));
  }
});

test('a suspended audio context cannot block captions indefinitely', async () => {
  const ctx = { resume: () => new Promise(() => {}) } as unknown as AudioContext;
  expect(await resumePlayback(ctx, 10)).toBe(false);
});

test('silence gives a microphone hint without rejecting a quiet voice', () => {
  expect(microphoneWarning([])).toContain('microphone');
  expect(microphoneWarning([new Float32Array(4096)])).toContain('mute');
  expect(microphoneWarning([new Float32Array([0, 0.001])])).toBeNull();
});

test('a text-only answer remains readable when speech synthesis is unavailable', async () => {
  globalThis.fetch = (async () => new Response(
    '{"heard":"Where?"}\n{"error":"TTS unavailable"}\n{"reply":"Top right."}\n',
  )) as typeof fetch;
  const popupCall = popup();
  await popupCall.run();
  const body = pillView(popupCall.state()).body;
  expect(body.kind).toBe('caption');
  if (body.kind === 'caption') {
    expect(body.text).toContain('Top right.');
    expect(body.text).toContain('TTS unavailable');
  }
});
