'use client';
// One draft attachment above the composer. A picture shows itself — a 32 px
// thumbnail at its real shape (cropped only past 3:4 / 4:1, where a sliver
// or a ribbon would say nothing). Anything else shows its name, and a picture
// the webview can't decode (TIFF, HEIC, camera RAW) says so plainly: it still
// sends, and the message shows the app's own preview once the file is staged.
// Either way the cross is the keyboard stop, 24 px square, named for its file.
// The name shown is the one the person chose, without its staging id.
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import { attachmentLabel } from '@/shared/kernel/attachmentName';
import { CloseIcon } from '@/shared/ui/icons';
import { Lightbox } from '@/shared/ui/markdown/Lightbox';
import { looksLikeImage, useLocalPreview } from '@/shared/state/localPreviews';

/** Formats the webview cannot show, whether or not the OS gave them a MIME type. */
const NO_PREVIEW_EXT = /\.(heic|heif|tiff?|cr2|cr3|nef|arw|dng|raf|orf|rw2)$/i;

export function AttachmentChip({
  file,
  removeLabel,
  onRemove,
}: {
  file: File;
  removeLabel: (name: string) => string;
  onRemove: () => void;
}) {
  const name = attachmentLabel(file.name);
  const [large, setLarge] = useState(false);
  // useComposerAttachments started the decode on add; this follows it.
  const seen = useLocalPreview(file.name);
  const preview = looksLikeImage(file) ? seen : null;
  const noPreview = NO_PREVIEW_EXT.test(name) || (looksLikeImage(file) && seen === null);
  const remove = (
    <button
      type="button"
      aria-label={removeLabel(name)}
      className="-mr-1 grid size-6 shrink-0 cursor-pointer place-items-center rounded-sm text-text-tertiary hover:text-text-primary"
      onClick={onRemove}
    >
      <CloseIcon className="size-3" />
    </button>
  );

  if (preview === null) {
    return (
      <span
        title={name}
        className="inline-flex max-w-[20rem] items-center gap-1 rounded-md bg-hover px-2 py-0 text-xs text-text-secondary"
      >
        <span className="truncate">{name}</span>
        {noPreview && <span className="shrink-0 text-text-tertiary">{t().chat.composer.attachNoPreview}</span>}
        {remove}
      </span>
    );
  }

  return (
    <span title={name} className="inline-flex items-center gap-1 rounded-md bg-hover p-1 pr-1.5 text-xs">
      {preview === undefined ? (
        // Still decoding (milliseconds): a quiet tile the thumbnail replaces.
        <span aria-hidden="true" className="block size-8 rounded-sm bg-surface-raised" />
      ) : (
        // Too small to tell three screenshots apart: a click shows it whole.
        <button type="button" aria-label={`${t().chat.markdown.openImage}: ${name}`} className="cursor-zoom-in rounded-sm" onClick={() => setLarge(true)}>
          <img
            src={preview.url}
            alt={name}
            width={preview.width}
            height={preview.height}
            className="block h-8 w-auto min-w-6 max-w-32 rounded-sm object-cover"
          />
        </button>
      )}
      {large && preview && <Lightbox src={preview.url} alt={name} onClose={() => setLarge(false)} />}
      {remove}
    </span>
  );
}
