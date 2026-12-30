// Pull presentable links out of a reply — markdown links first (they carry
// titles), then bare URLs. YouTube ids and direct images get special cards.
// Also reads the `media` line: what `show_media` found for the caller.
import type { ContentItem } from '@/features/butler/domain/content';
import type { LinkCard } from '@/features/butler/domain/phase';
import { detectEmbed } from '@/shared/ui/markdown/embedDetect';

const MAX_CARDS = 8;

function toCard(url: string, title?: string): LinkCard | null {
  try {
    const parsed = new URL(url);
    if (!/^https?:$/.test(parsed.protocol)) return null;
    const embed = detectEmbed(url);
    return {
      url,
      title: title?.trim() || parsed.hostname.replace(/^www\./, ''),
      host: parsed.hostname.replace(/^www\./, ''),
      youtubeId: embed?.provider === 'youtube' ? embed.id : undefined,
      isImage: /\.(png|jpe?g|gif|webp)(\?|$)/i.test(parsed.pathname),
    };
  } catch {
    return null;
  }
}

export function extractLinks(reply: string): LinkCard[] {
  const cards = new Map<string, LinkCard>();
  // [title](url) markdown links…
  for (const m of reply.matchAll(/\[([^\]]{1,80})\]\((https?:\/\/[^\s)]+)\)/g)) {
    const card = toCard(m[2], m[1]);
    if (card) cards.set(card.url, card);
  }
  // …then bare URLs not already captured.
  for (const m of reply.matchAll(/https?:\/\/[^\s)\]}"'<>]+/g)) {
    if (!cards.has(m[0])) {
      const card = toCard(m[0]);
      if (card) cards.set(card.url, card);
    }
  }
  return [...cards.values()].slice(0, MAX_CARDS);
}

/** The `media` line is tool output off the wire: only an https picture, or a
 * video or model from the one site each may come from, gets a card. */
export function toMedia(value: unknown): ContentItem | null {
  if (typeof value !== 'object' || value === null) return null;
  const { kind, url, title, source } = value as Record<string, unknown>;
  if (typeof url !== 'string' || !url.startsWith('https://') || typeof title !== 'string') return null;
  const from = detectEmbed(url)?.provider;
  const known =
    kind === 'image' || kind === 'gif'
      ? 'image'
      : kind === 'video' && from === 'youtube'
        ? 'video'
        : kind === 'model' && from === 'sketchfab'
          ? 'model'
          : null;
  return known && { id: url, kind: known, url, title, host: typeof source === 'string' ? source : '' };
}
