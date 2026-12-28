'use client';
// THE image in model output and on user attachments. Three states instead of
// one silent broken glyph: a skeleton while the bytes are on their way, the
// picture (with ZoomableImage's lightbox) once they land, and an error card
// carrying the reference itself when they never do.
//
// `data:`/`blob:` and the sites Regent finds pictures on render straight
// through. A picture on any other site is a card that opens it in the browser
// (`PICTURE_SITES` says why). A LOCAL path cannot render: the CSP has no
// `asset:` scheme and the webview has no filesystem access, so its bytes come
// from the deacon's `image.get` (within-root check + size cap on that side)
// and are held in a small per-session cache, because every streamed delta
// re-renders this list.
//
// Except when the window still holds the File: a pasted or dropped image
// shows from its local preview, the moment its decode lands. And a `pending`
// attachment (echoed, not yet staged) is never asked of the deacon at all —
// there is no file to serve yet, and asking is what used to stick the error
// card on it. It waits in the slot until its staged path arrives.
import { useContext, useEffect, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { openExternal } from '@/shared/infrastructure/opener';
import { deaconRequest } from '@/shared/infrastructure/rpc/client';
import { classifyImageSrc, inFile } from '@/shared/kernel/imageRef';
import { useActiveSession } from '@/shared/state/activeSession';
import { type CachedImage, cacheImage, cachedImage } from '@/shared/state/imageCache';
import { type LocalPreview, localSize, useLocalPreview } from '@/shared/state/localPreviews';
import { ExternalIcon } from '@/shared/ui/iconsMedia';
import { MarkdownFile } from '@/shared/ui/markdown/markdownFile';
import { ZoomableImage } from '@/shared/ui/markdown/ZoomableImage';

interface ImageGetResult {
  readonly mime?: string;
  readonly data_uri?: string;
  /** The original's size, when the deacon reports it. */
  readonly width?: number;
  readonly height?: number;
}

const sized = (value: ImageGetResult | undefined): CachedImage['aspect'] =>
  typeof value?.width === 'number' && typeof value.height === 'number' && value.width > 0 && value.height > 0
    ? { width: value.width, height: value.height }
    : undefined;

/** Whether the effect may ask `image.get`: only for a local path, with no
 * local preview showing, once it is staged. */
export const canFetch = (local: boolean, preview: LocalPreview | undefined, pending: boolean): boolean =>
  local && preview === undefined && !pending;

export function RegentImage({
  src,
  alt,
  pending = false,
  capped = false,
}: {
  src: string;
  alt?: string;
  pending?: boolean;
  /** A picture in the person's own message: cropped past 320 px tall. */
  capped?: boolean;
}) {
  const s = t().chat.markdown;
  const session = useActiveSession();
  const file = useContext(MarkdownFile);
  const found = classifyImageSrc(src);
  const ref = file === undefined ? found : inFile(found, file.folder);
  const local = ref.kind === 'local';
  const live = useLocalPreview(local ? ref.path : undefined) ?? undefined;
  // A blob that won't load (revoked under it) falls back to `image.get`, once.
  const [blobFailed, setBlobFailed] = useState(false);
  const preview = blobFailed ? undefined : live;
  // The shape outlives the bytes: an evicted picture keeps its box.
  const shape = local ? localSize(ref.path) : undefined;
  // A remote/inline reference is already loadable; a local one starts as
  // whatever the cache has (a re-render must not re-fetch) and is otherwise
  // resolved by the effect below.
  const [resolved, setResolved] = useState<CachedImage | undefined>(() =>
    local ? cachedImage(session, ref.path) : { uri: ref.path },
  );
  const [failed, setFailed] = useState(false);
  const fetchable = canFetch(local, preview, pending);

  useEffect(() => {
    if (!local) {
      setResolved({ uri: ref.path });
      setFailed(false);
      return;
    }
    if (!fetchable) return;
    const hit = cachedImage(session, ref.path);
    if (hit !== undefined) {
      setResolved(hit);
      setFailed(false);
      return;
    }
    let alive = true;
    setResolved(undefined);
    setFailed(false);
    void deaconRequest<ImageGetResult>('image.get', {
      path: ref.path,
      ...(session === undefined ? {} : { session_id: session }),
    }).then((result) => {
      if (!alive) return;
      const value = result.ok ? result.value : undefined;
      const uri = value?.data_uri;
      if (typeof uri !== 'string' || uri === '') {
        setFailed(true);
        return;
      }
      const image = { uri, aspect: sized(value) };
      cacheImage(session, ref.path, image);
      setResolved(image);
    });
    return () => {
      alive = false;
    };
  }, [local, ref.path, session, fetchable]);

  if (ref.kind === 'elsewhere') return <PictureElsewhere url={ref.path} alt={alt} />;
  if (failed) return <ImageError reference={src} label={s.imageFailed} />;
  if (preview !== undefined) {
    return (
      <ZoomableImage
        src={preview.url}
        alt={alt}
        aspect={preview}
        capped={capped}
        onError={() => setBlobFailed(true)}
      />
    );
  }
  if (resolved === undefined) {
    return <ZoomableImage src="" alt={alt} status="loading" aspect={shape} capped={capped} />;
  }
  return (
    <ZoomableImage
      src={resolved.uri}
      alt={alt}
      aspect={resolved.aspect ?? shape}
      capped={capped}
      onError={() => setFailed(true)}
    />
  );
}

/** A picture on a site Regent doesn't load from by itself: what it is and
 * where, and the whole address on hover, so a click is an informed one. */
function PictureElsewhere({ url, alt }: { url: string; alt?: string }) {
  const s = t().chat.markdown;
  const site = URL.canParse(url) ? new URL(url).hostname : url;
  return (
    <button
      type="button"
      title={url}
      onClick={() => openExternal(url)}
      className="my-2 flex max-w-full items-center gap-2 rounded-md bg-hover px-3 py-2 text-left transition-colors hover:bg-stroke-secondary"
    >
      <span className="min-w-0">
        {alt !== undefined && alt !== '' && (
          <span className="block truncate text-xs text-text-primary">{alt}</span>
        )}
        <span className="block truncate text-[11px] text-text-secondary">{s.pictureElsewhere(site)}</span>
      </span>
      <ExternalIcon className="size-3.5 shrink-0 text-text-secondary" />
    </button>
  );
}

/** What is left when there is no picture: say so, and keep the reference on
 * screen as selectable text so the user can copy it somewhere that can open
 * it. Rendered as text — never a link, never markup. */
function ImageError({ reference, label }: { reference: string; label: string }) {
  return (
    <span className="my-2 flex flex-col gap-1 rounded-md bg-hover px-3 py-2">
      <span className="text-xs text-text-secondary">{label}</span>
      <code className="select-all break-all font-mono text-[11px] text-text-tertiary">
        {reference}
      </code>
    </span>
  );
}
