// Butler Point's Share screen switch. While on, the voice server's
// screen-share marker is kept fresh (point_at treats it as off once 10 s old);
// off removes it at once. Off by default, and off again whenever Butler closes.
import { SPEECH_URL } from '@/shared/infrastructure/voice/ensure';
import { callHeaders } from '@/features/butler/data/speechClient';

export type ShareSend = (on: boolean) => Promise<void>;

/** Comfortably inside the server's 10 s freshness window. */
export const SHARE_BEAT_MS = 3000;

type Timers = {
  set: (fn: () => void, ms: number) => number;
  clear: (id: number) => void;
};

const realTimers: Timers = {
  set: (fn, ms) => window.setInterval(fn, ms),
  clear: (id) => window.clearInterval(id),
};

/** Shares now and every `every` ms; the returned stop turns it off once. A
 * failed send is dropped: sharing simply lapses, it never breaks the call.
 * Sends go one at a time, in order: an "on" still in flight when the owner
 * stops would otherwise land after the "off" and share again for 10 s. */
export function startScreenShare(
  send: ShareSend,
  every = SHARE_BEAT_MS,
  timers: Timers = realTimers,
): () => void {
  let queue: Promise<void> = Promise.resolve();
  const beat = (on: boolean) => {
    queue = queue.then(() => send(on)).catch(() => {});
  };
  beat(true);
  const id = timers.set(() => beat(true), every);
  let stopped = false;
  return () => {
    if (stopped) return;
    stopped = true;
    timers.clear(id);
    beat(false);
  };
}

type ShareOptions = {
  headers?: typeof callHeaders;
  fetcher?: typeof fetch;
  timers?: Timers;
  /** After every beat: whether the voice server took it. */
  onShared?: (on: boolean) => void;
};

/** Shares with the call that is open now, and only that one: the stop and every
 * heartbeat name its session, even on a rapid reopen. Pressed while the call is
 * still connecting, there is no session yet: each beat asks again until there
 * is. (Asked once, the button lit up and nothing was shared for that call.) */
export function shareCallScreen({ headers = callHeaders, fetcher = fetch, timers, onShared }: ShareOptions = {}) {
  let report!: (ok: boolean) => void;
  const ready = new Promise<boolean>((resolve) => { report = resolve; });
  let call = headers();
  const post = async (on: boolean) => {
    if (on && !(await call)['x-call-session']) call = headers();
    const auth = await call;
    if (!auth['x-call-session']) return false;
    const result = await fetcher(`${SPEECH_URL}/call/screen`, {
      method: 'POST',
      headers: { ...auth, 'content-type': 'application/json' },
      body: JSON.stringify({ on }),
      signal: AbortSignal.timeout(2000),
    });
    return result.ok;
  };
  const stop = startScreenShare(async (on) => {
    const ok = await post(on).catch(() => false);
    report(ok);
    if (on) onShared?.(ok);
  }, SHARE_BEAT_MS, timers);
  return { ready, stop };
}
