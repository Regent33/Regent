// Give every added file its staging id (see shared/kernel/attachmentName):
// drops and picks get `<uuid>-<name>`; pastes already carry `pasted-<uuid>-`.
import { ATTACHMENT_ID } from '@/shared/kernel/attachmentName';

/** `files`, each renamed to `<uuid>-<name>` unless it already has an id. A
 * renamed File wraps the same bytes; an already-named one is returned as is. */
export function withAttachmentIds(files: readonly File[]): File[] {
  return files.map((file) =>
    ATTACHMENT_ID.test(file.name)
      ? file
      : // The empty second part is for Bun (the test runtime): a lone File part
        // whose name was already read keeps that old name there. Free in the
        // webview, where Blob parts are references, not copies.
        new File([file, ''], `${crypto.randomUUID()}-${file.name}`, {
          type: file.type,
          lastModified: file.lastModified,
        }),
  );
}
