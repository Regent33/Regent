import type { AnswerStarted } from './responseTime';
// Speech-server I/O: the per-boot call token, and gapless chunk playback through the analyser (which also
// feeds the particle core).
import { SPEECH_URL, voiceToken } from '@/shared/infrastructure/voice/token';
import { t } from '@/shared/i18n/t';
import { type Failure, type Result, err, failure, ok } from '@/shared/kernel/result';

export { downsamplePcm16, wavBytes } from './wav';

// The Rust speech server gates /call/turn behind a per-boot token it never
// serves over HTTP: any local process could ask, a sandboxed command included.
// The App's shell reads it from $REGENT_HOME, where no sandbox can.
// Only a real token is kept: a failed read (server not up yet) is asked
// again next time instead of sending '' for the rest of the App's life.
// And only for a moment: when the server ends, another program could take its
// place in the middle of a call. Asking again costs a few milliseconds.
const KEPT_MS = 3000;
let generation = 0;
let callToken: string | null = null;
let provenAt = 0;
function keep(token: string) {
  callToken = token || null;
  provenAt = performance.now();
}
export async function fetchCallToken(read: () => Promise<string> = voiceToken): Promise<string> {
  if (callToken !== null && performance.now() - provenAt < KEPT_MS) return callToken;
  try {
    const reading = generation;
    const token = String((await read()) ?? '');
    if (reading !== generation) return '';
    keep(token);
    return token;
  } catch {
    return '';
  }
}

/** This window's own call session (Butler and Regent anywhere each have one),
 * named on every request so the voice server keeps their conversations apart:
 * another window never interrupts or talks into this one. */
let callSession: string | null = null;
let selectedLive: string | null = null;
export const liveModel = () => selectedLive;
/** Where this call's sound goes. */
export const liveWords = (model: string) => (model === 'local' ? 'Local audio' : 'Cloud audio');
const listeners = new Set<() => void>();
export function watchLiveModel(notify: () => void) {
  listeners.add(notify);
  return () => { listeners.delete(notify); };
}
function setLiveModel(model: string | null) {
  selectedLive = model;
  for (const listener of listeners) listener();
}

/** The App (re)starts the speech server on a Butler opening, and every boot
 * mints a new token; the old one answers 401 on every route. Its sessions go
 * with it. */
export function forgetCallToken(): void {
  if (selectedLive && callSession && callToken) {
    const session = callSession;
    const token = performance.now() - provenAt < KEPT_MS ? Promise.resolve(callToken) : voiceToken();
    void token.then((token) => fetch(SPEECH_URL + '/call/live/close', {
      method: 'POST', headers: { 'x-call-token': token, 'x-call-session': session },
      keepalive: true, redirect: 'error', signal: AbortSignal.timeout(2000),
    })).catch(() => undefined); // the server also expires abandoned connections
  }
  generation++;
  callToken = null;
  callSession = null;
  setLiveModel(null);
}

/** Headers for a call request: the token, and this window's session once it
 * has one. Throws without a token, so that no words, pictures or sound go to a
 * program that hasn't shown that it is Regent's voice server. */
export async function callHeaders(extra: Record<string, string> = {}): Promise<Record<string, string>> {
  const session = callSession;
  const token = await fetchCallToken();
  if (!token) throw new Error(t().butler.problems.noServer);
  return { ...extra, 'x-call-token': token, ...(session ? { 'x-call-session': session } : {}) };
}

const CALL_SESSION_TIMEOUT_MS = 20_000;

export async function requestCallSession(
  token: string,
  fetcher: typeof fetch = fetch,
  timeoutMs = CALL_SESSION_TIMEOUT_MS,
  opening = generation,
): Promise<Result<void, Failure>> {
  try {
    const response = await fetcher(`${SPEECH_URL}/call/session`, {
      method: 'POST',
      headers: { 'x-call-token': token },
      signal: AbortSignal.timeout(timeoutMs),
    });
    if (response.ok) {
      const body = (await response.json().catch(() => ({}))) as { session_id?: unknown; live_model?: unknown };
      if (opening !== generation || typeof body.session_id !== 'string' || !body.session_id.trim()) {
        return err(failure('voice-session', 'Voice call expired or missing its session ID.'));
      }
      callSession = body.session_id;
      keep(token);
      setLiveModel(typeof body.live_model === 'string' && body.live_model.trim() ? body.live_model : null);
      return ok(undefined);
    }
    const detail = (await response.text().catch(() => '')).trim();
    return err(failure('voice-session', detail || `Butler session failed (${response.status})`));
  } catch (cause) {
    const timedOut = cause instanceof DOMException && cause.name === 'TimeoutError';
    return err(
      failure(timedOut ? 'voice-session-timeout' : 'voice-session', String(cause), cause),
    );
  }
}

/** Give each Butler opening its own persisted chat session while retaining
 * context across every spoken/typed turn inside that opening. */
export async function beginCallSession(): Promise<Result<void, Failure>> {
  forgetCallToken();
  const opening = generation;
  const token = await fetchCallToken();
  if (!token) return err(failure('voice-session', t().butler.problems.noServer));
  return requestCallSession(token, fetch, CALL_SESSION_TIMEOUT_MS, opening);
}

/** Holds the source node currently playing, so a barge-in can stop it. */
export interface Playing {
  src: AudioBufferSourceNode | null;
}

/** A suspended webview may never settle resume(). Keep text replies usable. */
export async function resumePlayback(ctx: AudioContext, timeoutMs = 1200): Promise<boolean> {
  let timer: ReturnType<typeof setTimeout> | undefined;
  try {
    return await Promise.race([
      ctx.resume().then(() => ctx.state === 'running', () => false),
      new Promise<false>((resolve) => { timer = setTimeout(() => resolve(false), timeoutMs); }),
    ]);
  } finally {
    clearTimeout(timer);
  }
}

/** Decode a base64 WAV chunk and play it through the speakers.
 * `out` is the render path (duckable gain → analyser tap + destination), so
 * barge verification can duck a playing reply without stopping it — and the
 * analyser downstream of that gain reports the level actually being emitted. */
export async function playPcm(
  ctx: AudioContext,
  out: AudioNode,
  b64: string,
  signal: AbortSignal,
  playing: Playing,
  mark?: AnswerStarted,
): Promise<void> {
  if (signal.aborted) return;
  const bin = atob(b64);
  const bytes = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
  let audioBuf: AudioBuffer;
  try {
    audioBuf = await ctx.decodeAudioData(bytes.buffer);
  } catch {
    return;
  }
  if (signal.aborted) return;
  // A backgrounded window or a Bluetooth HFP/A2DP switch can leave the playback
  // context SUSPENDED: start() then schedules audio the frozen clock never
  // plays, 'onended' never fires, and the turn hangs on 'speaking' in silence.
  // Resume first so it actually plays.
  if (ctx.state === 'suspended' && !(await resumePlayback(ctx))) return;
  if (signal.aborted) return;
  const src = ctx.createBufferSource();
  src.buffer = audioBuf;
  src.connect(out); // duckable gain → analyser tap + speakers
  playing.src = src;
  await new Promise<void>((resolve) => {
    let settled = false;
    const finish = () => {
      if (settled) return; // onended and the watchdog must resolve exactly once
      settled = true;
      src.disconnect(); // don't leave finished nodes on the graph (grows over a call)
      if (playing.src === src) playing.src = null;
      resolve();
    };
    src.onended = finish;
    src.start();
    mark?.(audioBuf, ctx, ctx.currentTime);
    // ...and never await forever: if the clock is still frozen, onended won't
    // fire, so fall through after the clip's own length (+ slack). Worst case a
    // silent turn ADVANCES instead of wedging the whole call on 'speaking'.
    setTimeout(finish, (audioBuf.duration + 0.5) * 1000);
  });
}
