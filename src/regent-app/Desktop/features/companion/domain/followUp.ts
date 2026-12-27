// Hands-free follow-ups for Regent anywhere: after an answer the mic stays
// open until Esc, and the next spoken question is found the way Butler's call
// finds one (the same gates, counted in the same ~43 ms frames). Pure: fed
// one frame's level at a time.
import {
  adaptNoiseFloor,
  confirmsSpeechWindow,
  shouldEndUtterance,
  sustainGate,
  voiceGate,
} from '@/features/butler/domain/vad';

/** Samples per recorded frame: Butler's VAD constants count ~43 ms frames. */
export const FOLLOW_FRAME = 2048;
/** Frames held while waiting, so speech isn't clipped at its first syllable. */
export const KEEP_WHILE_QUIET = 12;
const WINDOW = 4; // ~170 ms rolling onset window, as Butler's call
const ACTIVE = 3; // of which this many must cross the gate
const MIN_VOICED = 4; // ~170 ms of voice: shorter is a click or a cough

export type Heard = 'quiet' | 'start' | 'speaking' | 'end' | 'dropped';

export class FollowUp {
  private floor = 0;
  private levels: number[] = [];
  private speechLike: boolean[] = [];
  private speaking = false;
  private silence = 0;
  private voiced = 0;
  private captured = 0;

  /** One frame: `start` when a question begins, `end` when it is over, and
   * `dropped` when what started was too short to be one. */
  push(rms: number, speechLike: boolean): Heard {
    if (!this.speaking) {
      this.levels = [...this.levels, rms].slice(-WINDOW);
      this.speechLike = [...this.speechLike, speechLike].slice(-WINDOW);
      if (!confirmsSpeechWindow(this.levels, this.speechLike, voiceGate(this.floor), ACTIVE)) {
        this.floor = adaptNoiseFloor(this.floor, rms, true);
        return 'quiet';
      }
      this.speaking = true;
      this.voiced = ACTIVE;
      this.captured = WINDOW;
      this.silence = 0;
      return 'start';
    }
    this.captured += 1;
    if (rms > sustainGate(this.floor)) {
      this.voiced += 1;
      this.silence = 0;
    } else {
      this.silence += 1;
    }
    if (!shouldEndUtterance(this.silence, this.captured, this.voiced)) return 'speaking';
    const enough = this.voiced >= MIN_VOICED;
    this.speaking = false;
    this.levels = [];
    this.speechLike = [];
    return enough ? 'end' : 'dropped';
  }
}
