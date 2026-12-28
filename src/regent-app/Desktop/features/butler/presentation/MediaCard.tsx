'use client';
// What Regent is showing you: the picture edge to edge, and one slim bar under
// it with its name, the earlier ones as thumbnails, and the way out. The bar
// is the handle: drag it anywhere, and the corner sizes it (the picture keeps
// its shape). It glides between the middle and the side as the stage changes.
// Full screen, the bar stays, and its way out leaves full screen first.
import { animated, useSpring } from '@react-spring/web';
import { useEffect, useRef, useState } from 'react';
import { type ContentItem } from '@/features/butler/domain/content';
import { BAR_HEIGHT, placeMedia } from '@/features/butler/domain/mediaPlacement';
import { MediaView, startRatio } from '@/features/butler/presentation/MediaView';
import { useDragResize } from '@/features/butler/presentation/useDragResize';
import { useFullScreen } from '@/features/butler/viewmodels/useFullScreen';
import { t } from '@/shared/i18n/t';
import { openExternal } from '@/shared/infrastructure/opener';
import { fillScreen } from '@/shared/state/fullScreen';
import { Button } from '@/shared/ui/Button';
import { CloseIcon, CollapseIcon, ExpandIcon, PlayIcon } from '@/shared/ui/icons';
import { CubeIcon, ExternalIcon } from '@/shared/ui/iconsMedia';
import { detectEmbed } from '@/shared/ui/markdown/embedDetect';

const still = () => matchMedia('(prefers-reduced-motion: reduce)').matches;

function Thumb({ item, onShow }: { item: ContentItem; onShow: () => void }) {
  const embed = detectEmbed(item.url);
  const picture = item.kind === 'image' ? item.url : embed?.provider === 'youtube' ? embed.thumbnailUrl : null;
  const label = t().butler.media.show(item.title);
  return (
    <button
      type="button"
      title={label}
      aria-label={label}
      onClick={onShow}
      className="relative grid size-8 shrink-0 place-items-center overflow-hidden rounded-md bg-hover text-text-secondary transition-transform hover:scale-105 active:scale-95"
    >
      {picture && <img src={picture} alt="" draggable={false} className="absolute inset-0 size-full object-cover" />}
      {item.kind === 'video' && <PlayIcon className="relative size-3.5 text-white drop-shadow" />}
      {item.kind === 'model' && <CubeIcon className="size-4" />}
    </button>
  );
}

export interface MediaCardProps {
  /** Earlier ones first; the last is the one on show. */
  readonly kept: readonly ContentItem[];
  readonly centred: boolean;
  /** The right edge of the panels open on the left. */
  readonly panels: number;
  /** Where Regent's words begin, under the card. */
  readonly floor?: number;
  readonly view: { readonly width: number; readonly height: number };
  readonly z: number;
  readonly onFocus: () => void;
  readonly onShow: (item: ContentItem) => void;
  readonly onClose: (item: ContentItem) => void;
}

export function MediaCard({ kept, centred, panels, floor, view, z, onFocus, onShow, onClose }: MediaCardProps) {
  const s = t().butler;
  const item = kept[kept.length - 1];
  const [ratios, setRatios] = useState<Readonly<Record<string, number>>>({});
  // Where it was dragged or sized to; it stays there until the card closes.
  const [own, setOwn] = useState<{ x?: number; y?: number; width?: number }>({});
  const { x, y, width, ratio } = { ...placeMedia(view, ratios[item.id] ?? startRatio(item), centred, panels, floor), ...own };
  const [box, api] = useSpring(() => ({
    x,
    y,
    width,
    scale: still() ? 1 : 0.94,
    opacity: still() ? 1 : 0,
    config: { tension: 260, friction: 30 },
  }));
  useEffect(() => {
    void api.start({ x, y, width, scale: 1, opacity: 1, immediate: still() });
  }, [api, x, y, width]);
  const { drag, grip } = useDragResize(
    {
      getX: () => box.x.get(),
      getY: () => box.y.get(),
      getWidth: () => box.width.get(),
      getHeight: () => box.width.get() / ratio + BAR_HEIGHT,
      setPosition: (nx, ny) => void api.start({ x: nx, y: ny, immediate: true }),
      setSize: (nw) => void api.start({ width: nw, immediate: true }),
    },
    onFocus,
    (nx, ny) => setOwn((o) => ({ ...o, x: nx, y: ny })),
    (nw) => setOwn({ x: box.x.get(), y: box.y.get(), width: nw }),
  );
  const page = detectEmbed(item.url)?.sourceUrl ?? item.url;
  const card = useRef<HTMLElement>(null);
  const { full, toggle } = useFullScreen(card, fillScreen);
  const sizing = full ? s.media.exitFullScreen : s.media.fullScreen;
  const leaving = full ? s.media.exitFullScreen : s.media.close;
  return (
    <animated.section
      ref={card}
      role="dialog"
      aria-label={item.title}
      onPointerDown={onFocus}
      className={`absolute left-0 top-0 flex flex-col overflow-hidden text-text-primary ${full ? 'bg-paper' : 'pop-sheet rounded-2xl'}`}
      style={{ ...box, zIndex: z }}
    >
      <div className="min-h-0 w-full bg-hover" style={full ? { flex: 1 } : { aspectRatio: ratio }}>
        <MediaView
          key={item.id}
          item={item}
          zoom={!full}
          onRatio={(r) => setRatios((all) => (all[item.id] === r ? all : { ...all, [item.id]: r }))}
        />
      </div>
      <div
        className={`flex shrink-0 touch-none select-none items-center gap-1.5 pl-4 pr-3 ${full ? '' : 'cursor-grab active:cursor-grabbing'}`}
        style={{ height: BAR_HEIGHT }}
        {...(full ? {} : drag)}
      >
        <div className="min-w-0 flex-1">
          <p className="truncate text-[13px] font-semibold leading-tight">{item.title}</p>
          <p className="truncate text-[11px] leading-tight text-text-tertiary">{item.host}</p>
        </div>
        {kept.slice(0, -1).map((earlier) => (
          <Thumb key={earlier.id} item={earlier} onShow={() => onShow(earlier)} />
        ))}
        {/* A picture of yours is only here. */}
        {!page.startsWith('blob:') && (
          <Button
            variant="ghost"
            size="iconSm"
            aria-label={t().chat.markdown.embedOpenExternal}
            title={t().chat.markdown.embedOpenExternal}
            onClick={() => openExternal(page)}
          >
            <ExternalIcon className="size-4" />
          </Button>
        )}
        <Button variant="ghost" size="iconSm" aria-label={sizing} title={sizing} onClick={toggle}>
          {full ? <CollapseIcon className="size-4" /> : <ExpandIcon className="size-4" />}
        </Button>
        <Button variant="ghost" size="iconSm" aria-label={leaving} title={leaving} onClick={full ? toggle : () => onClose(item)}>
          <CloseIcon className="size-4" />
        </Button>
      </div>
      <div
        title={s.windows.resizeWindow}
        className="absolute bottom-0 right-0 size-3 cursor-nwse-resize touch-none"
        {...grip}
      />
    </animated.section>
  );
}
