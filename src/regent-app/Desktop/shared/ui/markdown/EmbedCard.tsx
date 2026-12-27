'use client';
// A consent-gated embed: label + (YouTube) thumbnail + a "Load" button — the
// iframe never mounts until the user clicks it, so no third-party frame or
// tracker loads just from rendering a chat message. Always keeps an "open
// externally" fallback link (via the shell opener) alongside the gate.
import { useContext, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { openExternal } from '@/shared/infrastructure/opener';
import { MapPinIcon, PlayIcon } from '@/shared/ui/icons';
import { CubeIcon, ExternalIcon } from '@/shared/ui/iconsMedia';
import type { EmbedDescriptor } from '@/shared/ui/markdown/embedDetect';
import { MarkdownFile } from '@/shared/ui/markdown/markdownFile';

/** Play and turn; nothing that reads this computer. */
const ALLOW = 'accelerometer; autoplay; encrypted-media; gyroscope; picture-in-picture';

/** The provider's own player. `live` starts it at once, silent (a talking
 * Regent and an open mic share the room); otherwise it waits to be played. */
export function EmbedFrame({ descriptor, live = false, fullScreen = true }: {
  descriptor: EmbedDescriptor;
  live?: boolean;
  fullScreen?: boolean;
}) {
  const youtube = descriptor.provider === 'youtube';
  const start = youtube ? '?autoplay=1&mute=1&rel=0' : '?autostart=1&ui_infos=0&ui_hint=0&ui_stop=0';
  // Sketchfab hides its name bar and buttons only for models whose owner pays
  // for that, so the viewer runs past its frame, top and bottom, and they fall
  // outside. The live card has its own bar: the name, who made it, a link to
  // the model's page and full screen.
  const cropped = live && descriptor.provider === 'sketchfab';
  const player = (
    <iframe
      src={descriptor.embedUrl + (live && descriptor.provider !== 'openstreetmap' ? start : '')}
      title={descriptor.label}
      // YouTube refuses to play for a page that hides where it is embedded
      // ("Error 153"); it learns the App's local address and nothing else.
      referrerPolicy="strict-origin-when-cross-origin"
      allow={ALLOW}
      allowFullScreen={fullScreen}
      className={cropped ? '-my-14 block h-[calc(100%+7rem)] w-full border-0' : 'block size-full border-0'}
    />
  );
  return cropped ? <div className="size-full overflow-hidden">{player}</div> : player;
}

export function EmbedCard({ descriptor }: { descriptor: EmbedDescriptor }) {
  const s = t().chat.markdown;
  const [loaded, setLoaded] = useState(false);
  const inFile = useContext(MarkdownFile) !== undefined;

  return (
    <div className="my-2 max-w-[420px] overflow-hidden rounded-md bg-hover">
      <div className="flex items-center justify-between gap-2 px-3 py-1.5">
        <span className="font-mono text-xs text-text-tertiary">
          {descriptor.label}
        </span>
        <button
          type="button"
          onClick={() => openExternal(descriptor.sourceUrl)}
          className="flex shrink-0 items-center gap-1 rounded-sm p-1 text-text-tertiary transition-colors hover:bg-stroke-secondary hover:text-text-primary"
          aria-label={s.embedOpenExternal}
          title={s.embedOpenExternal}
        >
          <ExternalIcon className="size-3.5" />
        </button>
      </div>
      {loaded ? (
        <div className={descriptor.provider === 'youtube' ? 'aspect-video' : 'h-[300px]'}>
          <EmbedFrame descriptor={descriptor} />
        </div>
      ) : (
        <button
          type="button"
          onClick={() => setLoaded(true)}
          aria-label={`${s.embedLoad} ${descriptor.label}`}
          className="group relative flex w-full items-center justify-center overflow-hidden bg-stroke-tertiary"
          style={{ aspectRatio: descriptor.provider === 'youtube' ? 16 / 9 : 16 / 10 }}
        >
          {descriptor.provider === 'youtube' && !inFile && (
            <img
              src={descriptor.thumbnailUrl}
              alt=""
              loading="lazy"
              className="absolute inset-0 size-full object-cover opacity-90 transition-opacity group-hover:opacity-100"
            />
          )}
          <span className="relative flex items-center gap-2 rounded-full bg-scrim px-4 py-2 text-sm font-medium text-on-accent">
            {descriptor.provider === 'youtube' ? (
              <PlayIcon className="size-5" />
            ) : descriptor.provider === 'sketchfab' ? (
              <CubeIcon className="size-5" />
            ) : (
              <MapPinIcon className="size-5" />
            )}
            {s.embedLoad}
          </span>
        </button>
      )}
    </div>
  );
}
