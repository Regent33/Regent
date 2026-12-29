// A Regent Create request is stored with the instructions the engine wrapped
// around it (create_command.rs, and an edit's in the Create page). Wherever a
// chat is shown, only what the person asked belongs in their bubble.

export const EDIT = 'Change the Regent Create project';
export const EDIT_TAIL = '\n\nBefore you change anything,';
const BRIEF = 'Make a Regent Create project from: ';
const BRIEF_TAIL = '\n\n1. load_tools(';
const KIND_TAIL = / \(make it a (?:motion|mockup|prototype)\)$/;

/** The person's own words from a stored user message. */
export function ownWords(stored: string): string {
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
