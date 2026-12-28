// A pasted folder travels as ONE attachment: its files, each with
// its path inside the folder. The deacon stages them with the same layout
// (`attachment.put` with this mime; dispatcher/attachment_ops.rs), and the
// session may read its attachments, so the agent reads `proj/src/a.php`.
import { t } from '@/shared/i18n/t';
import { fileToBase64 } from './eventDetails';

export const FOLDER_MIME = 'inode/directory';

/** Enough for a project's source, small enough to stage in one call: the
 * deacon takes at most 20 MB per attachment, and base64 adds a third.
 * The engine enforces both limits independently. */
export const FOLDER_LIMIT = { files: 200, bytes: 10 * 1024 * 1024 };

/** Never worth reading, and big enough to eat the limit on their own.
 * ponytail: a fixed list; honour .gitignore if owners hit other heavy dirs. */
export const SKIP_DIRS: ReadonlySet<string> = new Set(['.git', 'node_modules']);

export interface FolderFile {
  /** Path inside the folder, `/`-separated. */
  readonly rel: string;
  readonly file: File;
}

/** The FileSystemEntry shapes a paste or drop hands over (webkitGetAsEntry). */
export interface FolderEntry {
  readonly isFile: boolean;
  readonly isDirectory: boolean;
  readonly name: string;
  file?(ok: (file: File) => void, fail: (error: unknown) => void): void;
  createReader?(): {
    readEntries(ok: (entries: FolderEntry[]) => void, fail: (error: unknown) => void): void;
  };
}

export interface WalkedFolder {
  readonly files: FolderFile[];
  /** False when the limit left files out. */
  readonly complete: boolean;
  readonly unreadable: number;
}

async function* entries(dir: FolderEntry): AsyncGenerator<FolderEntry> {
  const reader = dir.createReader?.();
  if (!reader) throw new Error('Directory is unavailable');
  for (;;) {
    const batch = await new Promise<FolderEntry[]>((ok, fail) => reader.readEntries(ok, fail));
    if (batch.length === 0) return;
    yield* batch;
  }
}

/** A folder's files, breadth first (its own files before its subfolders'). */
export async function walkFolder(root: FolderEntry, limit = FOLDER_LIMIT): Promise<WalkedFolder> {
  const files: FolderFile[] = [];
  let bytes = 0;
  let complete = true;
  let unreadable = 0;
  const queue: [FolderEntry, string][] = [[root, '']];
  for (let next = queue.shift(); next !== undefined; next = queue.shift()) {
    const [dir, prefix] = next;
    try {
      for await (const entry of entries(dir)) {
        const rel = `${prefix}${entry.name}`;
        if (entry.isDirectory) {
          if (!SKIP_DIRS.has(entry.name)) queue.push([entry, `${rel}/`]);
          continue;
        }
        if (files.length >= limit.files) return { files, complete: false, unreadable };
        const read = entry.file?.bind(entry);
        const file = read ? await new Promise<File>(read).catch(() => null) : null;
        if (file === null) unreadable++;
        else if (bytes + file.size > limit.bytes) complete = false;
        else {
          bytes += file.size;
          files.push({ rel, file });
        }
      }
    } catch {
      unreadable++;
    }
  }
  return { files, complete, unreadable };
}

/** The one File that carries a folder to `attachment.put`. */
export async function folderBundle(name: string, files: readonly FolderFile[]): Promise<File> {
  const entries = await Promise.all(
    files.map(async ({ rel, file }) => ({ path: rel, data_base64: await fileToBase64(file) })),
  );
  return new File([JSON.stringify({ files: entries })], name, { type: FOLDER_MIME });
}

/** A walked folder → the attachment, plus what to say when it didn't all come. */
export async function packFolder(
  name: string,
  walked: WalkedFolder,
): Promise<{ file?: File; note?: string }> {
  const s = t().chat.composer;
  if (walked.files.length === 0) return { note: s.folderEmpty(name) };
  const notes = [
    walked.complete ? '' : s.folderPartial(name, walked.files.length),
    walked.unreadable > 0 ? s.folderUnreadable(name, walked.unreadable) : '',
  ].filter((note) => note !== '');
  const file = await folderBundle(name, walked.files);
  return notes.length > 0 ? { file, note: notes.join('\n') } : { file };
}

/** An item with no bytes to read: most likely a folder the webview couldn't open. */
export const unreadableNote = (name: string): string => t().chat.composer.unreadable(name);
