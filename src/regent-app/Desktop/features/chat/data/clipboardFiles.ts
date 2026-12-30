import { MAX_ATTACH_BYTES } from '../../../app/config/attachments';
import { type FolderEntry, packFolder, unreadableNote, walkFolder } from './folderBundle';

interface PasteEvent {
  clipboardData: {
    items: ArrayLike<{ kind: string; getAsFile(): File | null; webkitGetAsEntry?(): FolderEntry | null }>;
    files: ArrayLike<File>;
    getData(type: string): string;
  };
  preventDefault(): void;
}

/** Bytes a webview can't read: a folder copied in Explorer arrives as a File
 * with none, and staging it failed only after Send, with nothing said. */
const readable = async (file: File): Promise<boolean> => {
  try {
    await file.slice(0, 1).arrayBuffer();
    return true;
  } catch {
    return false;
  }
};

export async function pasteFiles(
  event: PasteEvent,
  onFiles: (files: readonly File[]) => void,
  onProblem: (problem: string) => void = () => {},
): Promise<void> {
  const clipboard = event.clipboardData;
  // Entries must be taken now: the clipboard is gone after this event.
  const items = Array.from(clipboard.items).flatMap((item) => {
    if (item.kind !== 'file') return [];
    const entry = item.webkitGetAsEntry?.() ?? null;
    const file = item.getAsFile();
    return file || entry?.isDirectory ? [{ file, entry }] : [];
  });
  const picked = items.length > 0 ? items : Array.from(clipboard.files, (file) => ({ file, entry: null }));
  if (picked.length === 0) return;
  // Prevent the browser's empty paste synchronously, before reading image bytes.
  if (clipboard.getData('text/plain') === '') event.preventDefault();
  const problems: string[] = [];
  const named = await Promise.all(
    picked.map(async ({ file, entry }): Promise<File | null> => {
      if (entry?.isDirectory === true) {
        const packed = await packFolder(entry.name, await walkFolder(entry));
        if (packed.note !== undefined) problems.push(packed.note);
        return packed.file ?? null;
      }
      if (!file) return null;
      if (!file.type.startsWith('image/') || file.size > MAX_ATTACH_BYTES) {
        if (await readable(file)) return file;
        problems.push(unreadableNote(file.name));
        return null;
      }
      // Clipboard screenshots usually all have the same name, e.g. image.png.
      const name = file.name || `image.${file.type.split('/')[1] || 'png'}`;
      return new File([await file.arrayBuffer()], `pasted-${crypto.randomUUID()}-${name}`, {
        type: file.type,
        lastModified: file.lastModified,
      });
    }),
  );
  const files = named.filter((file): file is File => file !== null);
  if (files.length > 0) onFiles(files);
  // Adding files clears the composer's message, so problems go last.
  if (problems.length > 0) onProblem(problems.join('\n'));
}
