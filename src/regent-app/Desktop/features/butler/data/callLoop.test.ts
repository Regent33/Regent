// The whole listening loop on a fake microphone: words spoken across the end
// of a turn are the next question, not noise to drop with the turn.
import { afterEach, beforeEach, expect, test } from 'bun:test';
import { startCallLoop } from './callLoop';
import type { CallSinks, PlaybackSink } from './callTypes';
import { fetchCallToken, forgetCallToken, requestCallSession } from './speechClient';

// The voice server has shown that it is Regent's own.
beforeEach(async () => { await fetchCallToken(async () => 'proven'); });

const realFetch = globalThis.fetch;
afterEach(() => { forgetCallToken(); globalThis.fetch = realFetch; });

const tick = () => new Promise((resolve) => setTimeout(resolve, 5));
const voice = Float32Array.from({ length: 2048 }, (_, i) => 0.3 * Math.sin((i * Math.PI) / 120));
const quiet = new Float32Array(2048);

function call(server: (path: string, turn: number) => Response) {
  const ducked: boolean[] = [];
  const posts: string[] = [];
  globalThis.fetch = (async (url: unknown) => {
    const path = new URL(String(url)).pathname;
    posts.push(path);
    return server(path, posts.filter((p) => p === path).length);
  }) as typeof fetch;
  const proc = { disconnect() {}, connect() {} };
  const ctx = { sampleRate: 48000, createScriptProcessor: () => proc } as unknown as AudioContext;
  const source = { connect() {}, disconnect() {} } as unknown as MediaStreamAudioSourceNode;
  const playback = {
    node: { fftSize: 32, getFloatTimeDomainData: (a: Float32Array) => a.fill(0) },
    out: {},
    duck: (on: boolean) => ducked.push(on),
    ctx: { state: 'running' },
  } as unknown as PlaybackSink;
  const sinks: CallSinks = {
    setPhase() {}, setHeard() {}, setReply() {}, setFiller() {}, setError() {}, setQuestion() {},
    waitForVisual: () => Promise.resolve(), finalizeVisual: () => Promise.resolve(),
  };
  const loop = startCallLoop(ctx, source, playback.node, playback, sinks);
  const hear = (frame: Float32Array, times: number) => {
    for (let i = 0; i < times; i++) {
      loop.processor.onaudioprocess?.call(loop.processor, {
        inputBuffer: { getChannelData: () => frame },
      } as unknown as AudioProcessingEvent);
    }
  };
  return { loop, hear, posts, ducked };
}

/** A turn whose end the test decides. */
function openTurn(first: string) {
  let end = () => {};
  const body = new ReadableStream<Uint8Array>({
    start(c) {
      c.enqueue(new TextEncoder().encode(`${first}\n`));
      end = () => c.close();
    },
  });
  return { response: new Response(body), end: () => end() };
}

const turns = (posts: string[]) => posts.filter((p) => p === '/call/turn' || p === '/call/text').length;

test('a question spoken as the answer ends is still asked', async () => {
  const turn = openTurn('{"reply":"Paris."}');
  const c = call((path, n) => {
    if (path === '/call/verify') return new Response('{"heard":"What about Spain?"}\n');
    return n === 1 ? turn.response : new Response('{"reply":"Madrid."}\n');
  });
  c.loop.submitText('What is the capital of France?');
  await tick();
  c.hear(voice, 10); // the caller starts while the turn is still open...
  turn.end();
  await tick();
  c.hear(voice, 10); // ...and finishes after it
  c.hear(quiet, 40);
  await tick();
  expect(c.posts).toContain('/call/verify');
  expect(turns(c.posts)).toBe(2);
  expect(c.ducked.at(-1)).toBe(false);
  c.loop.dispose();
});

// He talked on for a second or two after somebody had begun to speak.
test('he stops while they still talk, and hears the rest as their turn', async () => {
  const turn = openTurn('{"reply":"Paris is old and big."}');
  const c = call((path) => {
    if (path === '/call/words') return new Response('{"heard":"no what about"}');
    if (path === '/call/turn') return new Response('{"heard":"No, what about Spain?"}\n{"reply":"Madrid."}\n');
    return turn.response;
  });
  c.loop.submitText('Tell me about Paris.');
  await tick();
  for (let i = 0; i < 6; i++) {
    c.hear(voice, 4);
    await tick();
  }
  expect(c.posts).toEqual(['/call/text', '/call/words']); // one look was enough
  expect(c.ducked.at(-1)).toBe(false);
  c.hear(voice, 10);
  c.hear(quiet, 20);
  await tick();
  expect(turns(c.posts)).toBe(2);
  expect(c.posts).not.toContain('/call/verify');
  c.loop.dispose();
  turn.end();
});

test('stopping the call still drops words that were not finished', async () => {
  const turn = openTurn('{"reply":"Paris."}');
  const c = call(() => turn.response);
  c.loop.submitText('What is the capital of France?');
  await tick();
  c.hear(voice, 10);
  c.loop.stop();
  c.hear(quiet, 40);
  await tick();
  expect(c.posts).not.toContain('/call/verify');
  c.loop.dispose();
  turn.end();
});

const goLive = () => requestCallSession('token', (async () =>
  Response.json({ session_id: 'live', live_model: 'gemini-live-1' })) as unknown as typeof fetch);

test('talking over a live model sends it the new words, as sound', async () => {
  await goLive();
  const turn = openTurn('{"heard":"Tell me about Paris.","live":true}\n{"reply":"Paris is old.","live":true}');
  const c = call((path, n) => {
    if (path === '/call/verify') return new Response('{"heard":"What about Spain?"}\n');
    return n === 1 ? turn.response : new Response('{"reply":"Madrid.","live":true}\n');
  });
  c.loop.submitAudio([voice]);
  await tick();
  c.hear(voice, 10);
  c.hear(quiet, 40);
  await tick();
  expect(c.posts).toEqual(['/call/live', '/call/verify', '/call/live']);
  c.loop.dispose();
  turn.end();
});

test('its own voice coming back does not interrupt a live model', async () => {
  await goLive();
  const turn = openTurn('{"reply":"Paris is the capital of France.","live":true}');
  const c = call((path) => path === '/call/verify'
    ? new Response('{"heard":"the capital of France"}\n') : turn.response);
  c.loop.submitAudio([voice]);
  await tick();
  c.hear(voice, 10);
  c.hear(quiet, 40);
  await tick();
  expect(c.posts).toEqual(['/call/live', '/call/verify']);
  c.loop.dispose();
  turn.end();
});

// Holding the keys for a question taught him nothing about how loud they are,
// so any voice in the room cut him off (owner, 2026-12-28).
const said = (loud: number) => voice.map((v) => v * loud);
const heldThen = async (loud: number) => {
  const turn = openTurn('{"reply":"Paris is old and big."}');
  const c = call((path, n) => {
    if (path === '/call/words') return new Response('{"heard":"and now the weather"}');
    if (path === '/call/verify') return new Response('{"heard":"And now the weather."}\n');
    return n === 1 ? turn.response : new Response('{"reply":"Sunny."}\n');
  });
  c.loop.submitAudio(Array.from({ length: 30 }, () => voice), 48000);
  await tick();
  for (let i = 0; i < 8; i++) {
    c.hear(said(loud), 4);
    await tick();
  }
  c.hear(quiet, 20);
  await tick();
  const posts = [...c.posts];
  c.loop.dispose();
  turn.end();
  return posts;
};

test('a voice across the room does not cut in on a held question', async () => {
  expect(await heldThen(0.2)).toEqual(['/call/turn']);
});

test('they themselves still do', async () => {
  const posts = await heldThen(0.9);
  expect(posts).toContain('/call/words');
  expect(turns(posts)).toBe(2);
});

test('nor does that voice become a question once he has answered', async () => {
  const c = call(() => new Response('{"reply":"Paris."}\n'));
  c.loop.submitAudio(Array.from({ length: 30 }, () => voice), 48000);
  await tick();
  c.hear(quiet, 10);
  c.hear(said(0.2), 40);
  c.hear(quiet, 60);
  await tick();
  expect(turns(c.posts)).toBe(1);
  c.hear(voice, 30);
  c.hear(quiet, 90);
  await tick();
  expect(turns(c.posts)).toBe(2);
  c.loop.dispose();
});

test('Regent speaks up by himself only while nobody talks', async () => {
  const turn = openTurn('{"heard":"(news)"}');
  const c = call(() => turn.response);
  c.hear(voice, 4); // they have begun to speak
  expect(c.loop.tell('news')).toBe(false);
  c.loop.stop();
  expect(c.loop.tell('news')).toBe(true);
  await tick();
  expect(c.posts).toEqual(['/call/text']);
  expect(c.loop.tell('news')).toBe(false); // he is at it
  turn.end();
  await tick();
  expect(c.loop.tell('news')).toBe(true);
});
