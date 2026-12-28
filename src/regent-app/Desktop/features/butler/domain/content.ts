// What Butler "hands" the user mid-call: pictures, videos and 3D models, one
// at a time in the media card, earlier ones a tap away. Pure rules only.
import type { LinkCard } from '@/features/butler/domain/phase';

/** A GIF is an image: the browser plays it. */
export type ContentKind = 'image' | 'video' | 'model';

export interface ContentItem {
  /** The URL: showing the same thing twice brings it back, never doubles it. */
  readonly id: string;
  readonly kind: ContentKind;
  readonly url: string;
  readonly title: string;
  readonly host: string;
}

/** Promote a link card to the media card when it's an image or a YouTube
 * video: the rich cases ResultsWindow's thumbnail grid undersells. Plain
 * links return `null` and stay in the Results list. */
export function classifyLinkCard(card: LinkCard): ContentItem | null {
  const kind = card.youtubeId !== undefined ? 'video' : card.isImage ? 'image' : null;
  return kind && { id: card.url, kind, url: card.url, title: card.title, host: card.host };
}

/** How much one turn may open on its own. Butler HANDS you something; handing
 * over eight is dumping. A search for a single song ("Home by Flo Rida")
 * returns a whole page of videos, every one promotable. The best one opens;
 * the rest stay one click away in Results. */
const MAX_AUTO_PROMOTED = 1;

/** Split a turn's links into (a) items promoted to the media card and
 * (b) plain links that still flow to the Results grid, never both. Promotable
 * links beyond the cap are not discarded: they fall back to Results. */
export function splitLinks(cards: readonly LinkCard[]): {
  promoted: ContentItem[];
  plain: LinkCard[];
} {
  const promoted: ContentItem[] = [];
  const plain: LinkCard[] = [];
  for (const card of cards) {
    const item = promoted.length < MAX_AUTO_PROMOTED ? classifyLinkCard(card) : null;
    if (item) promoted.push(item);
    else plain.push(card);
  }
  return { promoted, plain };
}

/** The one on show plus as many thumbnails as fit in the card's bar. */
const MAX_KEPT = 5;

/** Puts `item` on show: the last of the list is the one you see. */
export function showItem(kept: readonly ContentItem[], item: ContentItem): readonly ContentItem[] {
  if (kept.at(-1)?.id === item.id) return kept;
  return [...kept.filter((k) => k.id !== item.id), item].slice(-MAX_KEPT);
}
