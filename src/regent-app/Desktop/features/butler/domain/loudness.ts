// Whose voice it is, by how loud it is at this microphone: they speak to it,
// a television or somebody else in the room doesn't.
import { isSpeechLikeFrame } from './vad';

const FRAME = 2048;

/** A frame of theirs reaches this part of how loud they are on the whole: a
 * word has quiet ends. */
export const USER_LEVEL_RATIO = 0.35;
/** All that was said reaches this part of it: 98 of 100 pieces of 0.8 s did, in
 * 192 spoken takes. A room's width away it is a third or less. */
const WHOLE_RATIO = 0.45;

/** How loud the voice in `frames` is, without the pauses. 0: there is none. */
export function voiceLevel(frames: readonly Float32Array[], gate: number): number {
  let [sum, voiced] = [0, 0];
  for (const all of frames) {
    for (let at = 0; at < all.length; at += FRAME) {
      const frame = all.subarray(at, at + FRAME);
      const rms = Math.sqrt(frame.reduce((square, v) => square + v * v, 0) / frame.length);
      if (rms <= gate || !isSpeechLikeFrame(frame, rms)) continue;
      sum += rms;
      voiced += 1;
    }
  }
  return voiced === 0 ? 0 : sum / voiced;
}

/** Whether `level` can be the one who sounds like `theirs`; nobody was heard
 * yet when that is 0. */
export const canBeThem = (level: number, theirs: number): boolean => theirs === 0 || level >= theirs * WHOLE_RATIO;
