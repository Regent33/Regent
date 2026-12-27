// What the page says to the model, and how it reads that back from history.
//
// A new brief goes through `/create`, the one command every surface shares.
// An edit is plain words that start the same way every time, so a reloaded
// conversation can show only what the person asked, not the instructions the
// page wrapped around it.
import type { TranscriptItem } from '@/shared/kernel/transcript';
import type { Kind } from './project';

const EDIT = 'Change the Regent Create project';
const BRIEF = 'Make a Regent Create project from: ';
const EDIT_TAIL = '\n\nBefore you change anything,';
const BRIEF_TAIL = '\n\n1. load_tools(';

/** How a picked kind is worded inside a brief. `/create` (regent-agent's
 * create_command.rs) tells the model to pick a kind only "if the brief doesn't
 * name one", so naming it here is all the command needs. */
const kindWords = (kind: Kind): string => `(make it a ${kind})`;
const KIND_TAIL = / \(make it a (?:motion|mockup|prototype)\)$/;

/** A new brief. `kind` is what the person picked, or nothing for Auto. */
export function createPrompt(brief: string, kind?: Kind): string {
  const text = brief.trim();
  if (text.startsWith('/create')) return text;
  return `/create ${text}${kind === undefined ? '' : ` ${kindWords(kind)}`}`;
}

export function editPrompt(slug: string, change: string): string {
  return (
    `${EDIT} "${slug}": ${change.trim()}${EDIT_TAIL} load_tools(["create_project","export_project"]) if they ` +
    `are not loaded and read the \`create\` skill. Read artifacts/create/${slug}/index.html and ` +
    `composition.json, keep everything the person did not ask to change, then call create_project with ` +
    `slug "${slug}". If it returns an error, fix exactly what it names and call it again.`
  );
}

export const sizePrompt = (slug: string, width: number, height: number): string =>
  editPrompt(slug, `make it ${width}x${height}. Change width and height in composition.json and lay the page out for that shape.`);

/** The person's own words from a stored user message. */
function shownText(stored: string): string {
  if (stored.startsWith(EDIT)) {
    const from = stored.indexOf('": ');
    const to = stored.indexOf(EDIT_TAIL);
    return from < 0 ? stored : stored.slice(from + 3, to < 0 ? undefined : to);
  }
  if (stored.startsWith(BRIEF)) {
    const to = stored.indexOf(BRIEF_TAIL);
    return stored.slice(BRIEF.length, to < 0 ? undefined : to).replace(KIND_TAIL, '');
  }
  return stored;
}

interface Row {
  readonly role?: string;
  readonly text?: string;
}

/** Stored `session.history` rows as transcript items: what was said, in order. */
export function historyItems(rows: readonly Row[]): TranscriptItem[] {
  return rows.flatMap((row): TranscriptItem[] => {
    if (typeof row.text !== 'string' || row.text === '') return [];
    if (row.role === 'user') return [{ kind: 'user', text: shownText(row.text) }];
    if (row.role === 'assistant') return [{ kind: 'assistant', text: row.text, streaming: false }];
    return [];
  });
}
