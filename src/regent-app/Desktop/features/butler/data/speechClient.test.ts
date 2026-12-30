import { describe, expect, test } from 'bun:test';
import { liveModel, liveWords, callHeaders, downsamplePcm16, fetchCallToken, forgetCallToken, requestCallSession } from './speechClient';

describe('Butler audio resampling', () => {
  test('preserves speech-band DC level from 48 kHz to 16 kHz', () => {
    const input = new Float32Array(480).fill(0.25);
    const pcm = downsamplePcm16(input, 48000);
    expect(pcm.length).toBe(160);
    expect(pcm.every((sample) => Math.abs(sample - 8192) <= 1)).toBe(true);
  });

  test('anti-aliases high-frequency three-sample noise instead of sampling it as speech', () => {
    const input = new Float32Array(480);
    for (let i = 0; i < input.length; i += 3) {
      input[i] = 1;
      input[i + 1] = -1;
      input[i + 2] = 0;
    }
    const pcm = downsamplePcm16(input, 48000);
    expect(Math.max(...pcm.map(Math.abs))).toBeLessThanOrEqual(1);
  });
});

describe('Butler session handshake', () => {
  test('returns success for an accepted call session', async () => {
    const fetcher = (() => Promise.resolve(new Response(JSON.stringify({ session_id: 's42' }), { status: 200 }))) as typeof fetch;
    expect(await requestCallSession('token', fetcher, 20_000)).toEqual({
      ok: true,
      value: undefined,
    });
  });

  test('returns a typed server failure', async () => {
    const fetcher = (() =>
      Promise.resolve(new Response('Butler agent is unavailable', { status: 503 }))) as typeof fetch;
    const result = await requestCallSession('token', fetcher, 20_000);
    expect(result.ok).toBe(false);
    if (!result.ok) expect(result.error.kind).toBe('voice-session');
  });

  test('returns a typed timeout instead of hanging on Connecting', async () => {
    const fetcher = (() =>
      Promise.reject(new DOMException('The operation timed out', 'TimeoutError'))) as typeof fetch;
    const result = await requestCallSession('token', fetcher, 20_000);
    expect(result.ok).toBe(false);
    if (!result.ok) expect(result.error.kind).toBe('voice-session-timeout');
  });
});

describe('fetchCallToken', () => {
  test('a failed read is not kept, and a restarted server is asked again', async () => {
    const answers = ['', 'first', 'second'];
    const read = async () => {
      const token = answers.shift();
      if (!token) throw new Error('the voice server has not started yet');
      return token;
    };
    forgetCallToken();
    expect(await fetchCallToken(read)).toBe('');
    expect(await fetchCallToken(read)).toBe('first');
    expect(await fetchCallToken(read)).toBe('first');
    forgetCallToken();
    expect(await fetchCallToken(read)).toBe('second');
  });

  test('the token comes over the shell, never over HTTP', async () => {
    const seen: string[] = [];
    const old = globalThis.fetch;
    globalThis.fetch = (async (url: string) => {
      seen.push(String(url));
      return new Response('{}');
    }) as unknown as typeof fetch;
    try {
      forgetCallToken();
      expect(await fetchCallToken(async () => 'shell')).toBe('shell');
      expect(seen).toEqual([]);
    } finally {
      globalThis.fetch = old;
    }
  });
});

// Butler and Regent anywhere together, 2026-10-19: each window names its
// own session, so neither interrupts or talks into the other.
describe('the call session id', () => {
  test('is kept from the handshake, sent on later calls, and dropped with the token', async () => {
    forgetCallToken();
    const session = (async () =>
      new Response(JSON.stringify({ session_id: 's7' }), { status: 200 })) as unknown as typeof fetch;
    expect((await requestCallSession('tok', session)).ok).toBe(true);
    const headers = await callHeaders({ 'content-type': 'text/plain' });
    expect(headers['x-call-session']).toBe('s7');
    expect(headers['content-type']).toBe('text/plain');
    expect(headers['x-call-token']).toBe('tok');
    forgetCallToken();
    // Without a token nothing goes out: who answers there may be anybody.
    expect(await callHeaders().catch(() => 'refused')).toBe('refused');
    await fetchCallToken(async () => 'next');
    expect((await callHeaders())['x-call-session']).toBeUndefined();
  });
});

test('a missing session cannot send a call into another open window', async () => {
  const empty = (async () => new Response('{}')) as unknown as typeof fetch;
  expect((await requestCallSession('tok', empty)).ok).toBe(false);
});

test('a late opening cannot steal the newer window session', async () => {
  let finish!: (res: Response) => void;
  const pending = new Promise<Response>((resolve) => { finish = resolve; });
  const old = requestCallSession('tok', (() => pending) as unknown as typeof fetch);
  forgetCallToken();
  const current = (async () => Response.json({ session_id: 'current' })) as unknown as typeof fetch;
  expect((await requestCallSession('tok', current)).ok).toBe(true);
  finish(Response.json({ session_id: 'old' }));
  expect((await old).ok).toBe(false);
  expect((await callHeaders())['x-call-session']).toBe('current');
  forgetCallToken();
});

test('a live model belongs only to the accepted session and clears on close', async () => {
  forgetCallToken();
  const open = (model?: string) => requestCallSession('token', (async () =>
    Response.json({ session_id: 'isolated', live_model: model })) as typeof fetch);
  expect((await open('gemini-live-1')).ok).toBe(true);
  expect(liveModel()).toBe('gemini-live-1');
  expect(liveWords('gemini-live-1')).toBe('Cloud audio');
  expect(liveWords('local')).toBe('Local audio');
  forgetCallToken();
  expect(liveModel()).toBeNull();
  await open();
  expect(liveModel()).toBeNull();
  forgetCallToken();
});
