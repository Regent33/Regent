import { expect, test } from 'bun:test';
import { cameraTransport } from './cameraTransport';

test('a slow frame must finish before camera off and queued pictures are discarded', async () => {
  let unblock!: () => void;
  const paused = new Promise<void>((resolve) => { unblock = resolve; });
  const calls: string[] = [];
  const headers = Promise.resolve({ 'x-call-session': 'one' });
  const sender = cameraTransport(headers, (async (url, init) => {
    expect(new Headers(init?.headers).get('x-call-session')).toBe('one');
    const frame = String(url).endsWith('/frame');
    calls.push(frame ? 'frame' : JSON.parse(String(init?.body)).state);
    if (frame) await paused;
    return new Response('{}');
  }) as typeof fetch);
  await sender.status('on', 'test');
  void sender.frame(new Blob());
  await new Promise((resolve) => setTimeout(resolve, 0));
  void sender.frame(new Blob());
  const off = sender.status('off', '');
  expect(calls).toEqual(['on', 'frame']);
  unblock();
  await off;
  expect(calls).toEqual(['on', 'frame', 'off']);
});

test('a missing session never uploads to whichever call opened last', async () => {
  let sent = false;
  const sender = cameraTransport(Promise.resolve({}), (async () => {
    sent = true;
    return new Response('{}');
  }) as unknown as typeof fetch);
  await sender.frame(new Blob());
  expect(sent).toBe(false);
});

// The voice server hadn't shown that it is Regent's own: the camera sends nothing, and says nothing.
test('without a token nothing goes out, and the refusal is nobody else\'s error', async () => {
  let sent = 0;
  const sender = cameraTransport(Promise.reject(new Error('no server')), (async () => { sent++; return new Response(); }) as unknown as typeof fetch);
  await new Promise((wait) => setTimeout(wait, 5));
  await sender.frame(new Blob(['x']));
  expect(sent).toBe(0);
});
