// Butler Point in step with the voice (plan E): a mark waits for the spoken
// sentence that names it, instead of appearing when the tool returns, which
// was before a word was said (live, 2026-10-18). Pure.
import type { PointLine } from '@/features/butler/data/pointer';

const words = (s: string) => s.toLowerCase().match(/[\p{L}\p{N}]+/gu) ?? [];

/** Does `said` name this point? Strictly: its `target` or `label` as a whole
 * phrase of several words, or one word of four letters or more ("File").
 * Loosely: that phrase's longest word of four letters or more ("hypotenuse"
 * in "the hypotenuse c"). A lone "a" (side a, or the article) never counts. */
export function names(said: string, point: PointLine, loose = false): boolean {
  const heard = ` ${words(said).join(' ')} `;
  return [point.target, point.label].some((name) => {
    const parts = words(name ?? '');
    if (parts.length === 0) return false;
    const longest = parts.reduce((a, b) => (b.length > a.length ? b : a));
    if (loose) return longest.length >= 4 && heard.includes(` ${longest} `);
    return (parts.length > 1 || longest.length >= 4) && heard.includes(` ${parts.join(' ')} `);
  });
}

/** The voice waits this long after its mark is shown, so the mark lands
 * first (owner, 2026-10-18): the arrow flies for up to 900 ms, then the
 * circle draws for 650 ms. */
export const POINT_LEAD_MS = 1200;

/** How long a sentence still waits for the mark shown at `shownAt`. */
export function leadLeft(shownAt: number | null, now: number, lead = POINT_LEAD_MS): number {
  return shownAt === null ? 0 : Math.max(0, shownAt + lead - now);
}

/** The marks a turn has found but not shown yet. */
export class PointQueue {
  private waiting: PointLine[] = [];
  private shown = false;
  /** The last point is a step they are doing: the next is theirs to see now. */
  private following = false;

  add(point: PointLine): void {
    this.waiting.push(point);
  }

  /** A point arrives: the turn's first shows at once, ahead of the voice
   * (with `say`, it comes before its sentence's audio exists); later ones
   * wait for the sentence that names them. The next step of a walkthrough only
   * comes once the last was clicked, so it shows at once too. */
  arrive(point: PointLine): PointLine | null {
    const next = this.following;
    this.following = point.wait === true;
    if (this.shown && !next) {
      this.add(point);
      return null;
    }
    this.shown = true;
    return point;
  }

  /** A sentence starts playing: the mark to show with it, if any. The one
   * it names by its whole name, else by its key word; or, while nothing is
   * up yet, the first one, so a reply that never says the name still points. */
  onSentence(said: string): PointLine | null {
    let pick = this.waiting.findIndex((p) => names(said, p));
    if (pick < 0) pick = this.waiting.findIndex((p) => names(said, p, true));
    if (pick < 0 && !this.shown) pick = 0;
    if (pick < 0 || pick >= this.waiting.length) return null;
    this.shown = true;
    return this.waiting.splice(pick, 1)[0] ?? null;
  }

  /** The reply is over: the marks never named, in order. */
  drain(): PointLine[] {
    const rest = this.waiting;
    this.waiting = [];
    return rest;
  }
}
