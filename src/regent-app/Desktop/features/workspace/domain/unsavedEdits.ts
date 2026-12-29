// Edits that aren't saved yet, kept while another file is open in the editor,
// and while the editor is closed. Both used to throw them away.

export interface OpenFile {
  readonly path: string;
  readonly text: string;
  /** Revision token from the read; `workspace.write` must echo it back. */
  readonly rev: string;
  /** Windows line ends on disk. The editor knows only one kind, so an untouched
   * file read "Not saved", and Save changed every line of it. */
  readonly crlf?: true;
}

/** A file as the editor takes it. */
export const opened = (path: string, text: string, rev: string): OpenFile =>
  text.includes('\r\n') ? { path, text: text.replaceAll('\r\n', '\n'), rev, crlf: true } : { path, text, rev };

/** `draft` with the line ends its file has. */
export const written = (file: OpenFile, draft: string): string => (file.crlf ? draft.replaceAll('\n', '\r\n') : draft);

/** A file as the editor holds it: what was read, and what it says now. */
export interface Buffer {
  readonly file: OpenFile;
  readonly draft: string;
}

/** What lies on the desk of one chat in one folder: the file that was open and
 * the edits waiting. The folder counts, since the same path in another folder
 * is another file. */
export interface Desk {
  readonly edits: UnsavedEdits;
  open?: string;
  /** What an open editor shows now. */
  shown?: () => Buffer | undefined;
}

const desks = new Map<string, Desk>();

export function deskOf(sessionId: string, root: string): Desk {
  const place = `${sessionId}\n${root}`;
  const desk = desks.get(place) ?? { edits: new UnsavedEdits() };
  desks.set(place, desk);
  return desk;
}

const edited = (shown: Buffer | undefined): shown is Buffer => shown !== undefined && shown.draft !== shown.file.text;

/** Every file with edits that aren't saved, in any chat: closing Regent ends them. */
export const unsavedFiles = (): string[] =>
  [...desks.values()].flatMap(({ edits, shown }) => {
    const now = shown?.();
    return [...edits.paths(), ...(edited(now) ? [now.file.path] : [])];
  });

/** The editor closes: what it showed waits here. */
export function leave(desk: Desk, shown: Buffer | undefined): void {
  delete desk.shown;
  if (shown === undefined) return;
  desk.edits.keep(shown);
  desk.open = shown.file.path;
}

export class UnsavedEdits {
  private readonly waiting = new Map<string, Buffer>();

  /** Another file is about to be shown: keep this one if it has edits. */
  keep(shown: Buffer | undefined): void {
    if (edited(shown)) this.waiting.set(shown.file.path, shown);
  }

  paths(): string[] {
    return [...this.waiting.keys()];
  }

  /** The edits waiting for `path`. They are the editor's again from here on,
   * with the revision they were made on, so a newer file is never overwritten. */
  take(path: string): Buffer | undefined {
    const buffer = this.waiting.get(path);
    this.waiting.delete(path);
    return buffer;
  }
}
