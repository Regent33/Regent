// Finds "Hey Regent" in the microphone's frames, and then hears out what is
// asked. Quiet costs a loudness check per frame. The start of anything said goes
// to the recognizer on this computer; when it isn't the phrase, the rest of it
// is dropped unheard.
import { handleCaptureFrame, handleIdleFrame } from '@/features/butler/data/capture';
import { earlySpeech } from '@/features/butler/data/earlySpeech';
import { createLoopState, frameRms } from '@/features/butler/data/loopState';
import { sustainGate, voiceGate } from '@/features/butler/domain/vad';

export interface Verdict {
  readonly wake: boolean;
  /** Too soon to tell: ask again with a little more. */
  readonly again: boolean;
  /** What was asked in the same breath as the phrase. */
  readonly rest: string;
}
/** What was asked, as it was said. */
export interface Asked {
  readonly frames: Float32Array[];
  readonly rate: number;
}
/** `done`: the speaker has stopped. */
export type Check = (frames: Float32Array[], rate: number, done: boolean) => Promise<Verdict>;

export interface WakeEvents {
  /** The phrase was heard; they may still be talking. */
  readonly wake: () => void;
  /** They asked, in the same breath or after a pause. */
  readonly request: (asked: Asked) => void;
  /** The phrase, and then nothing for `WAITS` seconds. */
  readonly over: () => void;
  /** The recognizer didn't answer. */
  readonly trouble: () => void;
}

/** Seconds of sound before the first look, and between two. */
const FIRST = 1.1;
const NEXT = 0.35;
/** Looks at one piece of speech before it ends. The phrase comes first. */
const MOST = 4;
/** How long it listens for a question after the phrase alone. It stopped at the
 * end of the phrase, and what was asked while the call opened was lost: "it just
 * listens" (owner, 2026-12-27). */
export const WAITS = 10;
const DROPPED = new Float32Array(0);
const NOTHING: Verdict = { wake: false, again: false, rest: '' };

interface Said {
  looks: number;
  due: number;
  other: boolean;
  woken: boolean;
  looking: Promise<void> | null;
}

export function wakeFrames(rate: number, check: Check, on: WakeEvents, along = earlySpeech()) {
  const s = createLoopState(1);
  let said: Said | null = null;
  let level = 0;
  let woken = false;
  let still = 0; // seconds of quiet since the phrase
  const look = async (mine: Said, frames: Float32Array[], done: boolean) => {
    const verdict = await check(frames, rate, done).catch(() => {
      if (mine.woken) return { wake: true, again: false, rest: '?' };
      on.trouble();
      return NOTHING;
    });
    if (verdict.wake && !mine.woken) {
      mine.woken = woken = true;
      still = 0;
      on.wake();
    }
    if (!mine.woken && (!verdict.again || mine.looks >= MOST)) mine.other = true;
    // Heard as something else at the end, it is still theirs.
    if (done && mine.woken && (verdict.rest || !verdict.wake)) on.request({ frames, rate });
  };
  return {
    level: () => level,
    push: (frame: Float32Array) => {
      level = frameRms(frame);
      if (!s.speaking) {
        handleIdleFrame(s, frame, level, voiceGate(s.noiseFloor));
        if (woken && (still += frame.length / rate) > WAITS) {
          woken = false;
          on.over();
        }
        if (!s.speaking) return;
        still = 0;
        s.userLevel = 0; // whoever speaks next, from wherever they are
        said = { looks: 0, due: FIRST, other: false, woken: false, looking: null };
        return;
      }
      const whole = handleCaptureFrame(s, frame, level, sustainGate(s.noiseFloor), rate, along.said);
      const mine = said;
      if (!mine) return;
      if (s.speaking) {
        if (woken) return along(s.buf, rate, level);
        if (mine.other) s.buf.fill(DROPPED);
        const seconds = (s.buf.length * frame.length) / rate;
        if (mine.other || mine.looking || seconds < mine.due) return;
        mine.looks += 1;
        mine.due = seconds + NEXT;
        mine.looking = look(mine, s.buf.slice(), false).finally(() => {
          mine.looking = null;
        });
        return;
      }
      said = null;
      if (!whole) return;
      // What follows the phrase after a pause is the question, whatever it is.
      if (woken && !mine.woken && !mine.looking) return on.request({ frames: whole, rate });
      void (mine.looking ?? Promise.resolve()).then(() => {
        if (mine.woken || !mine.other) return look(mine, whole, true);
      });
    },
  };
}
