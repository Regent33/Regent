// Pictures the window already holds. A pasted or dropped image is a `File`
// in memory; showing it through `image.get` meant staging it to disk, reading
// it back out of the deacon as base64 and inlining a data URI — the late load,
// and an outright failure while the session or the staged file didn't exist
// yet. A `blob:` URL of the File itself shows it at once, and decoding it once
// up front gives its real size, so the box is the right shape before the
// first pixel lands.
//
// Keyed by attachment name, which is unique (every attachment carries an id,
// see shared/kernel/attachmentName). A DRAFT or an unstaged message pins its
// entries — never evicted, whatever the budgets say — until `settle`. Settled
// ones are evicted oldest first past 40 entries or 200 MB of Files. Their
// SIZE outlives them, so an evicted picture still reserves its box.
import { useSyncExternalStore } from 'react';
import { baseName } from '@/shared/kernel/attachmentName';
import { isImageName } from '@/shared/kernel/imageRef';
import { tiffSize } from '@/shared/state/tiffSize';

export interface LocalPreview {
  readonly url: string;
  readonly width: number;
  readonly height: number;
}

type Size = { readonly width: number; readonly height: number };

interface Entry {
  readonly file: File;
  readonly ready: Promise<LocalPreview | undefined>;
  preview?: LocalPreview;
  /** The decode finished (with or without a picture). */
  done: boolean;
  /** Held by a draft or a message not yet staged: never evicted. */
  pinned: boolean;
  /** The session it was staged into; only that session's path matches. */
  session?: string;
}

/** Insertion order IS the LRU order: a re-remember or settle re-inserts. */
const entries = new Map<string, Entry>();
const sizes = new Map<string, Size>();
const MAX_ENTRIES = 40;
const MAX_BYTES = 200 * 1024 * 1024;
const MAX_SIZES = 500;
const listeners = new Set<() => void>();
const notify = () => {
  for (const listener of listeners) listener();
};

/** What is worth decoding: an image MIME type, or — for a native drop, which
 * builds its File with no type at all — an image file name. */
export const looksLikeImage = (file: File): boolean =>
  file.type.startsWith('image/') || isImageName(file.name);

function drop(name: string): void {
  const entry = entries.get(name);
  if (entry === undefined) return;
  entries.delete(name);
  if (entry.preview !== undefined) URL.revokeObjectURL(entry.preview.url);
}

/** Evict settled entries, oldest first, until both budgets hold again. */
function trim(): void {
  let bytes = 0;
  for (const entry of entries.values()) bytes += entry.file.size;
  for (const [name, entry] of entries) {
    if (entries.size <= MAX_ENTRIES && bytes <= MAX_BYTES) return;
    if (entry.pinned) continue;
    bytes -= entry.file.size;
    drop(name);
  }
}

/** Decode through an <img>, not `createImageBitmap`: it reads every format
 * the webview can show (SVG too), and the displayed <img> on the same URL
 * reuses this decode. A rejection means no preview; staging takes over. */
async function measure(file: File): Promise<LocalPreview | undefined> {
  const url = URL.createObjectURL(file);
  try {
    const img = new Image();
    img.src = url;
    await img.decode();
    if (img.naturalWidth > 0 && img.naturalHeight > 0) {
      return { url, width: img.naturalWidth, height: img.naturalHeight };
    }
  } catch {
    // Not decodable here (TIFF, a corrupt file) — fall through.
  }
  URL.revokeObjectURL(url);
  return undefined;
}

/**
 * Remember `file` as the picture for attachment `name`, pinned until
 * `settleLocalPreviews`: a blob URL plus its decoded size. `undefined` for a
 * non-image or an undecodable one. The same File asked for again (composer,
 * then submit) shares the first decode and is pinned again.
 */
export async function rememberLocalPreview(name: string, file: File): Promise<LocalPreview | undefined> {
  const known = entries.get(name);
  if (known !== undefined && known.file === file) {
    known.pinned = true;
    entries.delete(name);
    entries.set(name, known);
    return known.ready;
  }
  if (!looksLikeImage(file)) return undefined;
  drop(name);
  const ready = measure(file).then(async (preview) => {
    // A TIFF the webview cannot show still has a shape: its directory says so.
    const tiffShape = preview === undefined && /\.tiff?$/i.test(name) ? await tiffSize(file) : undefined;
    // Evicted or replaced while decoding: nothing would ever revoke this URL.
    if (entries.get(name) !== entry) {
      if (preview !== undefined) URL.revokeObjectURL(preview.url);
      return undefined;
    }
    entry.done = true;
    if (preview !== undefined) entry.preview = preview;
    const shape = preview ?? tiffShape;
    if (shape !== undefined) {
      sizes.delete(name);
      sizes.set(name, { width: shape.width, height: shape.height });
      if (sizes.size > MAX_SIZES) sizes.delete(sizes.keys().next().value ?? name);
    }
    notify();
    return preview;
  });
  const entry: Entry = { file, ready, done: false, pinned: true };
  entries.set(name, entry);
  trim();
  notify();
  return ready;
}

/** A draft chip was removed: let its File go. */
export function forgetLocalPreview(name: string): void {
  drop(name);
  notify();
}

/** These attachments left the draft and were staged into `session` (or the
 * send ended without staging): no longer pinned, and from now on their
 * staged path in that session finds them too. */
export function settleLocalPreviews(names: readonly string[], session?: string): void {
  for (const name of names) {
    const entry = entries.get(name);
    if (entry === undefined) continue;
    entry.pinned = false;
    if (session !== undefined) entry.session = session;
    entries.delete(name);
    entries.set(name, entry);
  }
  trim();
  notify();
}

/** `null`: known to have no picture; `undefined`: unknown or still decoding.
 * A bare name matches its entry; a path only as `…/attachments/<session>/
 * <name>` of the session it was staged into — a model's `out/chart.png` or
 * another session's file never borrows this window's picture. */
function previewAt(ref: string): LocalPreview | null | undefined {
  const parts = ref.split(/[/\\]/);
  const entry = entries.get(parts.at(-1) ?? ref);
  if (entry === undefined) return undefined;
  const staged =
    parts.length === 1 ||
    (entry.session !== undefined &&
      parts.at(-2) === entry.session &&
      parts.at(-3)?.toLowerCase() === 'attachments');
  if (!staged) return undefined;
  return entry.preview ?? (entry.done ? null : undefined);
}

/** The preview for an attachment name or its staged path, or undefined. */
export const localPreview = (ref: string): LocalPreview | undefined => previewAt(ref) ?? undefined;

/** The decoded size of attachment `ref`, even after its preview was let go. */
export const localSize = (ref: string): Size | undefined => sizes.get(baseName(ref));

export function subscribeLocalPreviews(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

/** `previewAt`, re-read whenever a decode lands or an entry changes — so a
 * picture decoded after its message echoed still shows up in that row. */
export function useLocalPreview(ref: string | undefined): LocalPreview | null | undefined {
  const read = () => (ref === undefined ? undefined : previewAt(ref));
  return useSyncExternalStore(subscribeLocalPreviews, read, read);
}

/** Test seam / explicit reset. */
export function clearLocalPreviews(): void {
  for (const name of [...entries.keys()]) drop(name);
  sizes.clear();
  notify();
}
