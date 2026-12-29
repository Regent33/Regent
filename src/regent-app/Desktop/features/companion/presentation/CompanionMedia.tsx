'use client';
// What Regent is showing you, beside the pointer: a picture, GIF, video or 3D
// model with its name under it. The same card as a drawing (CompanionCard),
// so an answer looks like one thing whatever it shows.
import { useState } from 'react';
import type { ContentItem } from '@/features/butler/domain/content';
import { BAR_HEIGHT } from '@/features/butler/domain/mediaPlacement';
import { MediaView, startRatio } from '@/features/butler/presentation/MediaView';
import { CARD_HEIGHT, CARD_WIDTH } from '@/features/companion/presentation/CompanionCard';
import { GLASS_SOLID } from '@/features/companion/presentation/PillParts';
import { t } from '@/shared/i18n/t';
import { openExternal } from '@/shared/infrastructure/opener';
import { CloseIcon, CollapseIcon, ExpandIcon } from '@/shared/ui/icons';
import { ExternalIcon } from '@/shared/ui/iconsMedia';
import { detectEmbed } from '@/shared/ui/markdown/embedDetect';

/** A tall picture is shown whole inside the tallest card. */
const SQUAREST = CARD_WIDTH / (CARD_HEIGHT - BAR_HEIGHT);

const ICON_BUTTON =
  'grid size-7 shrink-0 cursor-default place-items-center rounded-full bg-white/10 transition-colors hover:bg-white/20';

export function CompanionMedia({ item, full, onFull, onClose }: {
  item: ContentItem;
  /** Filling the overlay, which already covers the screen. The browser's own
   * full screen is refused here: this window never takes the focus. */
  full: boolean;
  onFull: (on: boolean) => void;
  onClose: () => void;
}) {
  const [ratio, setRatio] = useState(() => startRatio(item));
  const open = t().chat.markdown.embedOpenExternal;
  const s = t().butler.media;
  const toggle = () => onFull(!full);
  const sizing = full ? s.exitFullScreen : s.fullScreen;
  const leaving = full ? s.exitFullScreen : s.close;
  return (
    <div
      role="group"
      aria-label={item.title}
      className={`flex flex-col overflow-hidden ${full ? 'fixed inset-0 cursor-default' : 'rounded-[22px]'} motion-safe:animate-[fadeIn_200ms_var(--ease-pop)] ${GLASS_SOLID}`}
      style={full ? undefined : { width: CARD_WIDTH }}
      // Nothing to drag: it is the whole screen.
      onPointerDown={full ? (e) => e.stopPropagation() : undefined}
    >
      <div className="min-h-0 w-full bg-black/40" style={full ? { flex: 1 } : { aspectRatio: Math.max(SQUAREST, ratio) }}>
        <MediaView item={item} onRatio={setRatio} zoom={false} />
      </div>
      <div className="flex shrink-0 items-center gap-1.5 pr-3 pl-4" style={{ height: BAR_HEIGHT }}>
        <div className="min-w-0 flex-1">
          <p className="truncate text-[13px] leading-tight font-semibold">{item.title}</p>
          <p className="truncate text-[11px] leading-tight text-white/60">{item.host}</p>
        </div>
        <button
          type="button"
          aria-label={open}
          title={open}
          className={ICON_BUTTON}
          onClick={() => openExternal(detectEmbed(item.url)?.sourceUrl ?? item.url)}
        >
          <ExternalIcon className="size-4" />
        </button>
        <button type="button" aria-label={sizing} title={sizing} className={ICON_BUTTON} onClick={toggle}>
          {full ? <CollapseIcon className="size-4" /> : <ExpandIcon className="size-4" />}
        </button>
        <button type="button" aria-label={leaving} title={leaving} className={ICON_BUTTON} onClick={full ? toggle : onClose}>
          <CloseIcon className="size-4" />
        </button>
      </div>
    </div>
  );
}
