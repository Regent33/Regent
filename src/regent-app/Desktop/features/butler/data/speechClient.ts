import type { AnswerStarted } from './responseTime';
// Speech-server I/O: the per-boot call token, the 16kHz WAV encoding the
// server expects, and gapless chunk playback through the analyser (which also
// feeds the particle core).
import { invoke } from '@tauri-apps/api/core';
import { SPEECH_URL } from '@/shared/infrastructure/voice/ensure';
import { type Failure, type Result, err, failure, ok } from '@/shared/kernel/result';

// The Rust speech server gates /call/turn behind a per-boot token it never
// serves over HTTP: any local process could ask, a sandboxed command included.
// The App's shell reads it from $REGENT_HOME, where no sandbox can.
// Only a real token is kept: a failed read (server not up yet) is asked
// again next time instead of sending '' for the rest of the App's life.
let generation = 0;
let callToken: string | null = null;
const readToken = () => invoke<string>('voice_call_token');
export async function fetchCallToken(read: () => Promise<string> = readToken): Promise<string> {
  if (callToken !== null) return callToken;
  try {
    const reading = generation;
    const token = String((await read()) ?? '');
    if (reading !== generation) return '';
    callToken = token || null;
    return token;
  } catch {
    return '';
  }
}

/** This window's own call session (Butler and Regent anywhere each have one),
 * named on every request so the voice server keeps their conversations apart:
 * a call page or another window never interrupts or talks into this one. */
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
    void fetch(SPEECH_URL + '/call/live/close', {
      method: 'POST', headers: { 'x-call-token': callToken, 'x-call-session': callSession },
      keepalive: true, redirect: 'error', signal: AbortSignal.timeout(2000),
    }).catch(() => undefined); // the server also expires abandoned connections
  }
  generation++;
  callToken = null;
  callSession = null;
  setLiveModel(null);
}

/** Headers for a call request: the token, and this window's session once it
 * has one. */
export async function callHeaders(extra: Record<string, string> = {}): Promise<Record<string, string>> {
  const session = callSession;
  const token = await fetchCallToken();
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
  return requestCallSession(await fetchCallToken(), fetch, CALL_SESSION_TIMEOUT_MS, opening);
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

/** Downsample float frames to 16 kHz mono PCM16 and wrap in a WAV container. */
export function wavBytes(frames: Float32Array[], sampleRate: number): ArrayBuffer {
  const DST = 16000;
  let total = 0;
  for (const f of frames) total += f.length;
  const all = new Float32Array(total);
  let off = 0;
  for (const f of frames) {
    all.set(f, off);
    off += f.length;
  }
  const pcm = downsamplePcm16(all, sampleRate, DST);
  const len = pcm.length;
  const out = new ArrayBuffer(44 + len * 2);
  const dv = new DataView(out);
  const W = (o: number, s: string) => {
    for (let i = 0; i < s.length; i++) dv.setUint8(o + i, s.charCodeAt(i));
  };
  W(0, 'RIFF');
  dv.setUint32(4, 36 + len * 2, true);
  W(8, 'WAVE');
  W(12, 'fmt ');
  dv.setUint32(16, 16, true);
  dv.setUint16(20, 1, true);
  dv.setUint16(22, 1, true);
  dv.setUint32(24, DST, true);
  dv.setUint32(28, DST * 2, true);
  dv.setUint16(32, 2, true);
  dv.setUint16(34, 16, true);
  W(36, 'data');
  dv.setUint32(40, len * 2, true);
  for (let i = 0; i < len; i++) dv.setInt16(44 + i * 2, pcm[i], true);
  return out;
}

/** Box-filter resampling before decimation. The old nearest-sample path folded
 * ultrasonic/high-frequency mic noise into Whisper's speech band, degrading
 * recognition. Averaging each source interval is a cheap anti-alias filter. */
export function downsamplePcm16(
  input: Float32Array,
  sampleRate: number,
  targetRate = 16000,
): Int16Array {
  if (!(sampleRate > 0) || !(targetRate > 0) || input.length === 0) return new Int16Array();
  const ratio = sampleRate / targetRate;
  const len = Math.floor(input.length / ratio);
  const out = new Int16Array(len);
  for (let i = 0; i < len; i++) {
    const start = Math.min(input.length - 1, Math.floor(i * ratio));
    const end = Math.min(input.length, Math.max(start + 1, Math.floor((i + 1) * ratio)));
    let sum = 0;
    for (let j = start; j < end; j++) sum += input[j] ?? 0;
    const value = Math.max(-1, Math.min(1, sum / (end - start)));
    out[i] = Math.round(value < 0 ? value * 32768 : value * 32767);
  }
  return out;
}
