// Regent anywhere: what a held-key question tells Butler about where the
// caller is, so "explain this" has a referent. Pure.
type Pt = { readonly x: number; readonly y: number };
type Size = { readonly width: number; readonly height: number };

/** Shorter than this, letting go of Ctrl + Alt was a tap, not a question. */
export const MIN_SPEECH_S = 0.4;

/** The pointer's place on its screen in plain words: "top left", "middle". */
export function whereOnScreen({ x, y }: Pt, { width, height }: Size): string {
  const third = (v: number, max: number, low: string, high: string) =>
    v < max / 3 ? low : v > (2 * max) / 3 ? high : '';
  const words = [third(y, height, 'top', 'bottom'), third(x, width, 'left', 'right')].filter(Boolean);
  return words.length ? words.join(' ') : 'middle';
}

/** Appended (in brackets) to what they said; the voice server caps it at 400.
 * `fresh`: the screen was read for this question (Ctrl + Alt). A spoken
 * follow-up isn't read again: that read held the turn about 4 s, and the
 * model then looked again anyway (11 s for "hey, what's up?", live
 * 2026-10-20), so it is told when a look is worth it. */
export function companionNote(at: Pt, screen: Size, fresh = true): string {
  const read = fresh
    ? 'Use the screen result if present. Look with computer_use only if needed'
    : 'Use any earlier screen result. Look again only if they ask about it';
  // Live, 2026-10-18: "show me where the hypotenuse is on this picture" got a
  // generic drawing (the note only asked for drawings), and a screenshot that
  // missed the formula sent the model searching the disk for minutes.
  // The screen is read while they ask (the look-ahead). The words ride in
  // point_at's `say`, so one model call answers: "point, then speak" made a
  // second call that took 4-21 s (measured 2026-10-18).
  // Owner, 2026-10-20: it must also use the computer. "Answer from it" read as
  // look-only, so the note says acting is wanted; the deacon's card still asks
  // them before anything changes, so the model doesn't ask in words as well.
  return (
    `Regent anywhere: "this" is by their pointer (${whereOnScreen(at, screen)}). ${read}. ` +
    `Search workspace files only if asked. Where: point_at each part (mark circle) with say: ` +
    `your spoken answer. Ideas: diagram block beside their pointer. Open apps, set fields, ` +
    `click and type with computer_use: it asks them itself where it has to. Be brief.`
  );
}

export function heldLongEnough(frames: readonly Float32Array[], sampleRate: number): boolean {
  return frames.reduce((n, f) => n + f.length, 0) / sampleRate >= MIN_SPEECH_S;
}
