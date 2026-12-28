import type { Said } from '../domain/answerWindow';
import { SPEECH_URL } from '@/shared/infrastructure/voice/ensure';
import { voiceLanguageHint } from '@/shared/infrastructure/voice/protocol';
import { callHeaders, liveModel, wavBytes } from './speechClient';

/** `complete`: it sounds like all of it. `more`: they only stopped to think.
 * `again`: this computer hears fast enough to be asked while they still talk. */
type Heard = { complete: boolean; again: boolean; more?: boolean };
type Send = (frames: Float32Array[], rate: number, note?: string) => Promise<Heard | null>;

/** The level that counts as speech, and the one that counts as none, in a
 * still room. A humming one has its own: near its calmest moment, and far
 * under the voice. The server asks the same of what follows (`early.rs`). */
const VOICED = 0.004;
const QUIET = 0.001;
const NEAR_CALMEST = 2;
const UNDER_VOICE = 8;
/** Listening along: seconds of speech before the first try, seconds between
 * two, and how long a recording may get (past it, only pauses are sent). */
const FIRST = 0.6;
const NEXT = 0.28;
const LONGEST = 8;

/** Whether this computer hears fast enough to be asked while they talk. Learnt
 * once: each hold of the keys in Regent Everywhere is a new listener. */
let quick = false;

/** What was said so far goes to the voice server on this computer: at each
 * pause, and while they talk when it is quick. It has then heard the end
 * before the end, and can start on the answer. The final upload stays
 * authoritative. One for each caller: call it with every new frame. */
export function earlySpeech(note?: () => string, send: Send = prepare) {
  let recording: WeakRef<Float32Array[]> | undefined;
  let waiting = false;
  let quiet = 0;
  let voiced = 0;
  let loud = 0; // frames up to the last one with speech in it
  let sent = 0; // frames in the last recording sent
  let heardTo = 0; // frames in the last one that was heard, and how it sounded
  let sounds: Said = 'unknown';
  let [calmest, loudest] = [Infinity, 0];
  const observe = (frames: Float32Array[], rate: number, rms: number) => {
    const live = liveModel();
    if (frames !== recording?.deref()) {
      recording = new WeakRef(frames);
      quiet = voiced = loud = sent = heardTo = loudest = 0;
      calmest = Infinity;
      if (live) openLine(live);
    }
    if (live) return;
    const samples = frames.at(-1)?.length ?? 0;
    if (!samples || frames.length * samples > 16 * rate) return;
    // A microphone that has just opened gives pure zeros: that is no room.
    if (rms > 1e-5) calmest = Math.min(calmest, rms);
    loudest = Math.max(loudest, rms);
    const hum = Math.min(calmest * NEAR_CALMEST, loudest / UNDER_VOICE);
    if (rms > Math.max(VOICED, hum)) {
      voiced += samples;
      loud = frames.length;
    }
    quiet = rms <= Math.max(QUIET, hum) ? quiet + samples : 0;
    if (waiting || loud <= sent || voiced < 0.13 * rate) return;
    const pause = quiet >= (voiced >= 0.48 * rate ? 0.08 : 0.15) * rate;
    const along = quick && voiced >= FIRST * rate && frames.length * samples <= LONGEST * rate
      && (frames.length - sent) * samples >= NEXT * rate;
    if (!pause && !along) return;
    waiting = true;
    const upTo = (sent = frames.length);
    void send(frames.slice(), rate, note?.())
      .then((heard) => {
        quick = !!heard?.again;
        if (!heard || frames !== recording?.deref()) return;
        heardTo = upTo;
        sounds = heard.complete ? 'whole' : heard.more ? 'more' : 'some';
      })
      .catch(() => { /* The final turn still sends all audio. */ })
      .finally(() => { waiting = false; });
  };
  /** How it sounds, once everything said in this recording was heard. */
  const said = (frames: Float32Array[]): Said =>
    heardTo > 0 && heardTo >= loud && frames === recording?.deref() ? sounds : 'unknown';
  /** Nothing is being said right now. */
  const still = () => quiet > 0;
  return Object.assign(observe, { said, still });
}

/** The line to a live model is opened while they talk, so it is there when they
 * are done. No sound goes out yet. */
function openLine(model: string) {
  const url = new URL(`${SPEECH_URL}/call/live/ready`);
  url.searchParams.set('model', model);
  void callHeaders()
    .then((headers) => fetch(url, { method: 'POST', headers, redirect: 'error', signal: AbortSignal.timeout(2000) }))
    .catch(() => { /* The turn opens one itself. */ });
}

const prepare: Send = async (frames, rate, note) => {
  const reply = await postSpeech('/call/prepare', frames, rate, 1500, note);
  return reply?.status === 200 ? reply.json() : null;
};

/** Speech that isn't finished, for this call's session. Null: there is none
 * yet, or a live model hears the call itself (and gets its line ready). */
export async function postSpeech(path: string, frames: Float32Array[], rate: number, timeoutMs: number, note?: string) {
  const headers = await callHeaders();
  const live = liveModel();
  if (live) openLine(live);
  if (live || !headers['x-call-session']) return null;
  const url = new URL(SPEECH_URL + path);
  const language = voiceLanguageHint(navigator.language);
  if (language) url.searchParams.set('language', language);
  if (note) url.searchParams.set('note', note);
  return fetch(url, {
    method: 'POST', headers, body: wavBytes(frames, rate), signal: AbortSignal.timeout(timeoutMs),
  });
}
