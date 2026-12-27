// Finds "Hey Regent" in the microphone's frames. Quiet costs a loudness check
// per frame. The start of anything said goes to the recognizer on this
// computer; when it isn't the phrase, the rest of it is dropped unheard.
import { handleCaptureFrame, handleIdleFrame } from '@/features/butler/data/capture';
import { createLoopState, frameRms } from '@/features/butler/data/loopState';
import { sustainGate, voiceGate } from '@/features/butler/domain/vad';

export interface Verdict {
  readonly wake: boolean;
  /** Too soon to tell: ask again with a little more. */
  readonly again: boolean;
  /** What was asked in the same breath as the phrase. */
  readonly rest: string;
}
/** `done`: the speaker has stopped. */
export type Check = (frames: Float32Array[], rate: number, done: boolean) => Promise<Verdict>;

export interface WakeEvents {
  /** The phrase was heard; they may still be talking. */
  readonly wake: () => void;
  /** They stopped: the request, or '' when they only said the phrase. */
  readonly request: (rest: string) => void;
  /** The recognizer didn't answer. */
  readonly trouble: () => void;
}

/** Seconds of sound before the first look, and between two. */
const FIRST = 1.3;
const NEXT = 0.5;
/** Looks at one piece of speech before it ends. The phrase comes first. */
const MOST = 3;
const DROPPED = new Float32Array(0);
const NOTHING: Verdict = { wake: false, again: false, rest: '' };

interface Said {
  looks: number;
  due: number;
  other: boolean;
  woken: boolean;
  looking: Promise<void> | null;
}

export function wakeFrames(rate: number, check: Check, on: WakeEvents) {
  const s = createLoopState(1);
  let said: Said | null = null;
  let level = 0;
  const look = async (mine: Said, frames: Float32Array[], done: boolean) => {
    const verdict = await check(frames, rate, done).catch(() => {
      on.trouble();
      return NOTHING;
    });
    if (verdict.wake && !mine.woken) {
      mine.woken = true;
      on.wake();
    }
    if (!mine.woken && (!verdict.again || mine.looks >= MOST)) mine.other = true;
    if (done && mine.woken) on.request(verdict.rest);
  };
  return {
    level: () => level,
    push: (frame: Float32Array) => {
      level = frameRms(frame);
      if (!s.speaking) {
        handleIdleFrame(s, frame, level, voiceGate(s.noiseFloor));
        if (!s.speaking) return;
        s.userLevel = 0; // whoever speaks next, from wherever they are
        said = { looks: 0, due: FIRST, other: false, woken: false, looking: null };
        return;
      }
      const whole = handleCaptureFrame(s, frame, level, sustainGate(s.noiseFloor));
      const mine = said;
      if (!mine) return;
      if (s.speaking) {
        if (mine.other) s.buf.fill(DROPPED);
        const seconds = (s.buf.length * frame.length) / rate;
        if (mine.other || mine.woken || mine.looking || seconds < mine.due) return;
        mine.looks += 1;
        mine.due = seconds + NEXT;
        mine.looking = look(mine, s.buf.slice(), false).finally(() => {
          mine.looking = null;
        });
        return;
      }
      said = null;
      void (mine.looking ?? Promise.resolve()).then(() => {
        if (mine.woken || !mine.other) {
          if (whole) return look(mine, whole, true);
          if (mine.woken) on.request('');
        }
      });
    },
  };
}
