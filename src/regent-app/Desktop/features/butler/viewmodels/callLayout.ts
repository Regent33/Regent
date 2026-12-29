// Where things stand on a call. With a face in the middle, the words are at the
// right of it from the eyes down. Or his voice has the middle, and
// the words stand under it: never both (Settings, Appearance). Everything is
// measured in the dots the face is made of.
import { PORTRAITS, ROWS, type Who } from '@/shared/ui/dots/portrait';
import { FIELD } from '@/features/butler/viewmodels/voiceField';

/** From the bottom of the page up to where words may stand: over the call's bar. */
export const OVER_BAR = 108;
/** Up from the bottom: the eyes, the shoulder and the mouth, in dots. */
const [EYES, SHOULDER, MOUTH] = [71, 25, ROWS - 58];
/** Words beside the face need this much room. If it steps aside for them, all
 * of it stays on the page: so many dots reach out to its left. Else they stand under it. */
const [NARROW, REACH] = [226, 52];

export interface CallLayout {
  readonly beside: boolean;
  /** The words' box: `size` is the largest type for it, `height` all it may use. */
  readonly words: { readonly left: number; readonly top?: number; readonly width: number; readonly height: number; readonly size: number };
  /** The voice, when it is drawn instead of a face. */
  readonly voice?: { readonly left: number; readonly top: number; readonly width: number; readonly height: number };
  /** Where the middle of the face is, or of the voice. */
  readonly middle: number;
  /** Where the words come from. */
  readonly mouth: readonly [number, number];
}

/** `who` is on the call: nobody when only the voice is drawn. */
export function callLayout(w: number, h: number, pitch: number, who?: Who): CallLayout {
  const wide = Math.min(620, w * 0.84);
  const under = { left: (w - wide) / 2, width: wide, size: 26 };
  if (who === undefined) {
    const width = Math.min(w * 0.6, FIELD.w * 1.6, ((h - 118) * 0.5 * FIELD.w) / FIELD.h);
    const height = (width * FIELD.h) / FIELD.w;
    const top = (h - 118 - height) / 2;
    return {
      beside: false,
      words: { ...under, height: Math.max(64, h - OVER_BAR - top - height - 14) },
      voice: { left: (w - width) / 2, top, width, height },
      middle: w / 2,
      mouth: [w / 2, top + height / 2],
    };
  }
  const hair = PORTRAITS[who].hair * pitch;
  const aside = Math.max(0, NARROW - (w / 2 - hair - 34));
  const middle = w / 2 - (aside <= w / 2 - REACH * pitch ? aside : 0);
  const left = middle + hair;
  const room = Math.min(w - left - 34, 80 * pitch);
  return {
    beside: room >= NARROW,
    words:
      room >= NARROW
        ? { left, top: h - EYES * pitch, width: room, height: (EYES - SHOULDER) * pitch, size: Math.round(Math.min(42, Math.max(24, pitch * 5))) }
        : { ...under, height: 132 },
    middle,
    mouth: [middle + pitch, h - MOUTH * pitch],
  };
}
