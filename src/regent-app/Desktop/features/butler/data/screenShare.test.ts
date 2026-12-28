import { describe, expect, test } from 'bun:test';
import { shareCallScreen, startScreenShare } from './screenShare';

function fakeTimers() {
  let tick: (() => void) | undefined;
  let cleared = 0;
  return {
    timers: {
      set: (fn: () => void) => {
        tick = fn;
        return 7;
      },
      clear: (id: number) => {
        if (id === 7) cleared += 1;
      },
    },
    fire: () => tick?.(),
    cleared: () => cleared,
  };
}

const settle = () => new Promise((resolve) => setTimeout(resolve, 0));

describe('startScreenShare', () => {
  test('shares at once and keeps the marker fresh while on', async () => {
    const sent: boolean[] = [];
    const t = fakeTimers();
    startScreenShare(async (on) => void sent.push(on), 3000, t.timers);
    await settle();
    expect(sent).toEqual([true]);
    t.fire();
    t.fire();
    await settle();
    expect(sent).toEqual([true, true, true]);
  });

  test('stopping turns it off right away, once', async () => {
    const sent: boolean[] = [];
    const t = fakeTimers();
    const stop = startScreenShare(async (on) => void sent.push(on), 3000, t.timers);
    stop();
    stop();
    await settle();
    expect(sent).toEqual([true, false]);
    expect(t.cleared()).toBe(1);
  });

  test('off waits for a beat in flight, so a late beat cannot turn it back on', async () => {
    const sent: boolean[] = [];
    let land = () => {};
    const send = (on: boolean) => {
      sent.push(on);
      return on ? new Promise<void>((resolve) => (land = resolve)) : Promise.resolve();
    };
    const stop = startScreenShare(send, 3000, fakeTimers().timers);
    stop();
    await settle();
    expect(sent).toEqual([true]);
    land();
    await settle();
    expect(sent).toEqual([true, false]);
  });

  test('a failed send never throws into the call', () => {
    const t = fakeTimers();
    const stop = startScreenShare(() => Promise.reject(new Error('offline')), 3000, t.timers);
    let threw = false;
    try {
      t.fire();
      stop();
    } catch {
      threw = true;
    }
    expect(threw).toBe(false);
  });
});

describe('shareCallScreen', () => {
  const call = (session?: string) =>
    Promise.resolve({ 'x-call-token': 't', ...(session ? { 'x-call-session': session } : {}) } as Record<string, string>);
  function server(answers: Array<number | 'down'> = []) {
    const posts: string[] = [];
    const fetcher = (async (_url: string, init: RequestInit) => {
      const answer = answers.shift() ?? 200;
      if (answer === 'down') throw new Error('offline');
      posts.push(`${(init.headers as Record<string, string>)['x-call-session']} ${init.body}`);
      return new Response('{}', { status: answer });
    }) as unknown as typeof fetch;
    return { posts, fetcher };
  }

  // Pressed while Butler was still connecting, the button lit up and nothing
  // was ever shared for the whole call (owner, 2026-12-22).
  test('pressed before the call has an id, it starts once there is one', async () => {
    let id: string | undefined;
    const t = fakeTimers();
    const { posts, fetcher } = server();
    const heard: boolean[] = [];
    shareCallScreen({ headers: () => call(id), fetcher, timers: t.timers, onShared: (on) => heard.push(on) });
    await settle();
    expect(posts).toEqual([]);
    expect(heard).toEqual([false]);
    id = 'mine';
    t.fire();
    await settle();
    expect(posts).toEqual(['mine {"on":true}']);
    expect(heard).toEqual([false, true]);
  });

  test('stays with the call it started in, and stops only that one', async () => {
    let id = 'first';
    const t = fakeTimers();
    const { posts, fetcher } = server();
    const { stop } = shareCallScreen({ headers: () => call(id), fetcher, timers: t.timers });
    await settle();
    id = 'second';
    t.fire();
    stop();
    await settle();
    expect(posts).toEqual(['first {"on":true}', 'first {"on":true}', 'first {"on":false}']);
  });

  test('stopped before the call had an id, it leaves the next call alone', async () => {
    let id: string | undefined;
    const t = fakeTimers();
    const { posts, fetcher } = server();
    const { stop } = shareCallScreen({ headers: () => call(id), fetcher, timers: t.timers });
    await settle();
    id = 'next';
    stop();
    await settle();
    expect(posts).toEqual([]);
  });

  test('says so when the voice server refuses or is gone, and when it is back', async () => {
    const t = fakeTimers();
    const { fetcher } = server([200, 401, 'down', 200]);
    const heard: boolean[] = [];
    const { ready } = shareCallScreen({ headers: () => call('mine'), fetcher, timers: t.timers, onShared: (on) => heard.push(on) });
    expect(await ready).toBe(true);
    for (let i = 0; i < 3; i++) {
      t.fire();
      await settle();
    }
    expect(heard).toEqual([true, false, false, true]);
  });
});
