'use client';
// One picture, video or 3D model, filling whatever frame it is given: the
// media card in Butler, the card beside the pointer in Regent anywhere.
import { useCallback, useState } from 'react';
import type { ContentItem } from '@/features/butler/domain/content';
import { frameRatio } from '@/features/butler/domain/mediaPlacement';
import { t } from '@/shared/i18n/t';
import { Loader } from '@/shared/ui/Loader';
import { EmbedFrame } from '@/shared/ui/markdown/EmbedCard';
import { Lightbox } from '@/shared/ui/markdown/Lightbox';
import { detectEmbed } from '@/shared/ui/markdown/embedDetect';

/** Width over height before a picture has loaded, and for the players. */
export const startRatio = (item: ContentItem): number => (item.kind === 'video' ? 16 / 9 : 4 / 3);

export function MediaView({
  item,
  onRatio,
  zoom = true,
}: {
  item: ContentItem;
  onRatio?: (ratio: number) => void;
  /** A click opens the picture full size, and a player offers its own full
   * screen. Off in Regent anywhere: its window lets clicks through everywhere
   * but the card, and is refused full screen. */
  zoom?: boolean;
}) {
  const s = t().butler.media;
  const [state, setState] = useState<'loading' | 'ready' | 'failed'>('loading');
  const [zoomed, setZoomed] = useState(false);
  const unzoom = useCallback(() => setZoomed(false), []);
  if (item.kind !== 'image') {
    const player = detectEmbed(item.url);
    return player ? <EmbedFrame descriptor={player} live fullScreen={zoom} /> : null;
  }
  if (state === 'failed') {
    return <p className="grid size-full place-items-center px-6 text-center text-sm opacity-70">{s.failed}</p>;
  }
  const picture = (
    <span className="relative block size-full">
      {/* A GIF can take seconds to arrive. */}
      {state === 'loading' && <Loader className="absolute inset-0 grid place-items-center text-sm" />}
      <img
        src={item.url}
        alt={item.title}
        draggable={false}
        onLoad={(e) => {
          setState('ready');
          onRatio?.(frameRatio(e.currentTarget.naturalWidth / e.currentTarget.naturalHeight));
        }}
        onError={() => setState('failed')}
        className={`size-full object-contain transition-opacity duration-300 ${state === 'ready' ? 'opacity-100' : 'opacity-0'}`}
      />
    </span>
  );
  if (!zoom) return picture;
  return (
    <>
      <button
        type="button"
        aria-label={t().chat.markdown.openImage}
        onClick={() => setZoomed(true)}
        className="block size-full cursor-zoom-in"
      >
        {picture}
      </button>
      {zoomed && <Lightbox src={item.url} alt={item.title} onClose={unzoom} />}
    </>
  );
}
