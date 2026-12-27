// The transcript's words as they are on screen, for find in chat (Ctrl+F):
// reading them, painting the matches, scrolling to one. Matches are painted by
// the browser (CSS Custom Highlight API), so React's page is never rewritten.
// Without that API, find still counts and scrolls.
import { type TextPoint, findMatches } from '@/features/chat/domain/findText';

export interface Spot {
  readonly from: { readonly node: Text; readonly offset: number };
  readonly to: { readonly node: Text; readonly offset: number };
}

/** Not on screen as text: closed Thinking and tool details, spinners, labels
 * for screen readers, a drawing's own stylesheet. */
const UNSEEN = '[aria-hidden="true"], .sr-only, style, script, title, details:not([open]) > :not(summary)';
/** What a sentence runs through. Everything else starts a new block. */
const INLINE = new Set('A ABBR B CITE CODE DEL EM I INS KBD MARK Q S SMALL SPAN STRONG SUB SUP U VAR TSPAN'.split(' '));

function blockOf(node: Text): Element | null {
  let el = node.parentElement;
  while (el !== null && INLINE.has(el.tagName.toUpperCase())) el = el.parentElement;
  return el;
}

/** Every place `query` shows inside `view`, in reading order. */
export function findSpots(view: HTMLElement, query: string): Spot[] {
  const walker = document.createTreeWalker(view, NodeFilter.SHOW_ELEMENT | NodeFilter.SHOW_TEXT, (node) => {
    if (!(node instanceof Element)) return NodeFilter.FILTER_ACCEPT;
    return node.matches(UNSEEN) ? NodeFilter.FILTER_REJECT : NodeFilter.FILTER_SKIP;
  });
  const nodes: Text[] = [];
  while (walker.nextNode() !== null) nodes.push(walker.currentNode as Text);
  const spot = (at: TextPoint) => ({ node: nodes[at.piece], offset: at.offset });
  return findMatches(
    nodes.map((node) => ({ text: node.data, block: blockOf(node) })),
    query,
  ).map(({ from, to }) => ({ from: spot(from), to: spot(to) }));
}

export const sameSpot = (a: Spot, b: Spot): boolean => a.from.node === b.from.node && a.from.offset === b.from.offset;

/** Paints `spots` under one of the names in app/find.css; none clears it.
 * Static ranges: a live one empties itself each time a streamed word lands. */
export function paint(name: 'chat-find' | 'chat-find-current', spots: readonly Spot[]): void {
  if (typeof CSS === 'undefined' || !('highlights' in CSS)) return;
  if (spots.length === 0) {
    CSS.highlights.delete(name);
    return;
  }
  const highlight = new Highlight();
  for (const { from, to } of spots) {
    highlight.add(
      new StaticRange({ startContainer: from.node, startOffset: from.offset, endContainer: to.node, endOffset: to.offset }),
    );
  }
  if (name === 'chat-find-current') highlight.priority = 1;
  CSS.highlights.set(name, highlight);
}

function boxOf({ from, to }: Spot): DOMRect {
  const range = document.createRange();
  range.setStart(from.node, from.offset);
  range.setEnd(to.node, to.offset);
  return range.getBoundingClientRect();
}

/** A match's lower edge, measured from the top of the visible part of `view`. */
export const bottomIn = (view: HTMLElement, spot: Spot): number =>
  boxOf(spot).bottom - view.getBoundingClientRect().top;

/** Room for the find bar above and the composer below. */
const ABOVE = 64;
const BELOW = 180;

/** Brings a match into view, at once: also inside a code block that scrolls. */
export function reveal(view: HTMLElement, spot: Spot): void {
  for (let el = spot.from.node.parentElement; el !== null && el !== view; el = el.parentElement) {
    if (!/auto|scroll/.test(getComputedStyle(el).overflow)) continue;
    const at = boxOf(spot);
    const box = el.getBoundingClientRect();
    if (at.left < box.left || at.right > box.right) el.scrollLeft += at.left - box.left - box.width / 3;
    if (at.top < box.top || at.bottom > box.bottom) el.scrollTop += at.top - box.top - box.height / 3;
  }
  const at = boxOf(spot);
  const box = view.getBoundingClientRect();
  if (at.top < box.top + ABOVE || at.bottom > box.bottom - BELOW) view.scrollTop += at.top - box.top - box.height / 3;
}
