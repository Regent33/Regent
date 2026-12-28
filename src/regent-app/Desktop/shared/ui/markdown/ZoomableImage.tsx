'use client';
// An inline markdown image that opens a full-screen lightbox on click — a
// fixed, scrim-backed overlay closed by clicking the scrim, the image, or
// Esc. Matches the Overlay scrim/fade fidelity without pulling in the full
// Overlay chrome (no close button, no card border — just the image).
//
// `status` is the caller's fetch state, not the browser's: RegentImage passes
// 'loading' while a local path is still travelling through `image.get`, and
// the picture slot holds a skeleton until then. Nothing about the lightbox
// changes with it — an image that isn't there yet simply isn't clickable.
//
// `aspect` is the picture's real size when the caller knows it (a pasted File
// it decoded, or `image.get`'s width/height). The slot and the picture then
// share one box — natural width capped by the column, the image's own ratio —
// so nothing jumps when the pixels land. Without it: the generic slot.
//
// `capped` is for a picture in the person's own message: a 1:4 screenshot
// would otherwise stand 900 px tall in the bubble. It is cropped (object-cover)
// to 320 px, slot and picture alike so nothing jumps, and the lightbox still
// shows the whole image.
import { useCallback, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Lightbox } from '@/shared/ui/markdown/Lightbox';

export function ZoomableImage({
  src,
  alt,
  status = 'ready',
  aspect,
  capped = false,
  onError,
}: {
  src: string;
  alt?: string;
  status?: 'loading' | 'ready';
  aspect?: { width: number; height: number };
  capped?: boolean;
  onError?: () => void;
}) {
  const s = t().chat.markdown;
  const [open, setOpen] = useState(false);
  const close = useCallback(() => setOpen(false), []);

  if (status === 'loading') {
    // A span, not a div: markdown puts images inside a paragraph.
    return (
      <span
        role="status"
        aria-label={s.imageLoading}
        className={`my-2 block rounded-md bg-hover motion-safe:animate-pulse ${
          aspect === undefined ? 'h-40 w-full max-w-[320px]' : 'max-w-full'
        } ${capped ? 'max-h-80' : ''}`}
        style={
          aspect === undefined
            ? undefined
            : { width: aspect.width, aspectRatio: `${aspect.width} / ${aspect.height}` }
        }
      />
    );
  }

  return (
    <>
      <button
        type="button"
        aria-label={s.openImage}
        onClick={() => setOpen(true)}
        className="my-2 block max-w-full cursor-zoom-in rounded-md"
      >
        {/* width/height give the box its ratio before decode; h-auto keeps
            it when max-w-full narrows the width. */}
        <img
          src={src}
          alt={alt ?? ''}
          loading="lazy"
          width={aspect?.width}
          height={aspect?.height}
          onError={onError}
          className={`h-auto max-w-full rounded-md ${capped ? 'max-h-80 object-cover' : 'object-contain'}`}
        />
      </button>
      {open && <Lightbox src={src} alt={alt} onClose={close} />}
    </>
  );
}
