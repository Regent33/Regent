// What is written but not sent, per chat: it is still there after a look at
// another page. For as long as the App is open.
export interface Draft {
  readonly text: string;
  readonly files: readonly File[];
}

const NOTHING: Draft = { text: '', files: [] };
const drafts = new Map<string, Draft>();

/** A chat that has no name yet. */
export const NEW_CHAT = 'new';

export const draftOf = (chat: string): Draft => drafts.get(chat) ?? NOTHING;

export function keepDraft(chat: string, draft: Draft): void {
  if (draft.text === '' && draft.files.length === 0) drafts.delete(chat);
  else drafts.set(chat, draft);
}

/** Messages that waited for their turn go back into the box, before what
 * stands there. */
export function backIntoBox(chat: string, waiting: readonly { text: string; attachments?: readonly File[] }[]): void {
  if (waiting.length === 0) return;
  const now = draftOf(chat);
  keepDraft(chat, {
    text: [...waiting.map((w) => w.text), now.text].filter((text) => text !== '').join('\n\n'),
    files: [...waiting.flatMap((w) => w.attachments ?? []), ...now.files],
  });
}
