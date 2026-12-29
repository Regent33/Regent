// Is the camera sending a picture, or black? A virtual camera whose phone is
// not connected, or a shuttered one, sends frames the model would describe as
// "a dark room". Judged on a tiny luma sample (≤ 64×48, 0–255).
//
// Black = dark AND flat: mean < 10 and stddev < 12. This morning's real frame
// (mean 1.7, stddev 11.2) is black; a dim but lit room has far more spread.
const MEAN_MAX = 10;
const STDDEV_MAX = 12;
/** Frames in a row before the camera is called black (one dark blink is not). */
export const BLACK_STREAK = 3;

export function isBlackFrame(luma: Uint8ClampedArray | Uint8Array): boolean {
  const n = luma.length;
  if (n === 0) return false;
  let sum = 0;
  for (let i = 0; i < n; i++) sum += luma[i] as number;
  const mean = sum / n;
  let sq = 0;
  for (let i = 0; i < n; i++) sq += ((luma[i] as number) - mean) ** 2;
  return mean < MEAN_MAX && Math.sqrt(sq / n) < STDDEV_MAX;
}

export type WatchedState = 'on' | 'black';
/** Why it is black when it is not the picture: no picture arrives at all. */
export type BlackCause = 'nopicture';

/** Tracks the black streak. `accept(isBlack)` says whether to post the frame
 * (a black frame never is) and calls `onState` only when the state changes.
 * `fail()` counts a grab that gave nothing: the same streak of misses reports
 * black with the `nopicture` cause (an unplugged or stalled camera). */
export function createBlackWatch(onState: (s: WatchedState, cause?: BlackCause) => void) {
  let streak = 0;
  let misses = 0;
  let black = false;
  return {
    accept(isBlack: boolean): boolean {
      misses = 0;
      if (isBlack) {
        streak += 1;
        if (!black && streak >= BLACK_STREAK) {
          black = true;
          onState('black');
        }
        return false;
      }
      streak = 0;
      if (black) {
        black = false;
        onState('on');
      }
      return true;
    },
    fail(): void {
      misses += 1;
      if (!black && misses >= BLACK_STREAK) {
        black = true;
        onState('black', 'nopicture');
      }
    },
  };
}
