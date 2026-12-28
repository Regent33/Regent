// Butler Point's pacing within one turn: the mark goes first, then its words,
// on screen and aloud (owner, 2026-10-18). The first point shows the moment
// it arrives; the caption and each sentence's voice wait until its mark has
// had time to land; later points appear with the words that name them.
import { type PointLine, showPointer } from '@/features/butler/data/pointer';
import { PointQueue, leadLeft, names } from '@/features/butler/domain/pointSync';

const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));

/** How far a sentence's voice leads its words on screen: enough to be heard
 * first through the speakers' own delay (owner, 2026-10-20: "the voice comes
 * first then the text"). */
export const VOICE_LEAD_MS = 300;

type Show = ((text: string) => void) | undefined;

export class PointPacer {
  private readonly marks = new PointQueue();
  /** What has been spoken, for a mark that arrives after its words, and the
   * caption, which shows only what has been said. */
  private said = '';
  /** The reply as it streams: the caption for a turn that plays no audio. */
  private reply = '';
  /** When the last mark went up. */
  private shownAt: number | null = null;
  private held = 0;
  private wordsDue: ReturnType<typeof setTimeout> | undefined;

  constructor(private readonly signal: AbortSignal) {}

  private show(point: PointLine): void {
    showPointer(point, this.shownAt === null);
    this.shownAt = performance.now();
  }

  /** A point from the server: the turn's first shows at once; the rest wait
   * for their words (or show now, if those were already said). */
  point(point: PointLine): void {
    const late = names(this.said, point) || names(this.said, point, true);
    const now = late ? point : this.marks.arrive(point);
    if (now) this.show(now);
  }

  /** The reply text so far, put up once the last mark has landed. */
  caption(text: string, setReply: (text: string) => void): void {
    this.reply = text;
    clearTimeout(this.held);
    const wait = leadLeft(this.shownAt, performance.now());
    if (wait === 0) return setReply(text);
    this.held = window.setTimeout(() => {
      if (!this.signal.aborted) setReply(text);
    }, wait);
  }

  /** A sentence is about to play: its mark, then the wait for it to land. */
  async beforeSentence(say: string): Promise<void> {
    this.said += ` ${say}`;
    const mark = this.marks.onSentence(say);
    if (mark) this.show(mark);
    const wait = leadLeft(this.shownAt, performance.now());
    if (wait > 0) await sleep(wait);
  }

  /** A sentence's voice has just started: its words follow it on screen. */
  wordsAfterVoice(show: Show): void {
    if (!show) return;
    const said = this.said.trim();
    clearTimeout(this.wordsDue);
    this.wordsDue = setTimeout(() => {
      if (!this.signal.aborted) show(said);
    }, VOICE_LEAD_MS);
  }

  /** The voice is done: every word it said is up now, or the whole reply
   * when it said none (no audio played), so no turn ends without its text. */
  allWords(show: Show): void {
    clearTimeout(this.wordsDue);
    if (!show || this.signal.aborted) return;
    const said = this.said.trim();
    if (said !== '' || this.reply !== '') show(said || this.reply);
  }

  /** The reply is over: the marks it never named still show, in order. */
  async drain(): Promise<void> {
    for (const mark of this.marks.drain()) {
      if (this.signal.aborted) break;
      this.show(mark);
      await sleep(1_400);
    }
  }
}
