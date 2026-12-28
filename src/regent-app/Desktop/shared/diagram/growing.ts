// A diagram while it is still being written: what is there of its JSON so far,
// closed where it can be closed, is already a diagram. So it grows on screen as
// the model writes it, instead of appearing when the block is done.
import { isKindName } from './kindTags';
import type { PresentSpec } from './presentSpec';
import { validate } from './presentValidate';

/** The JSON up to the last thing in it that is whole, with everything that is
 * open closed: an entry of a list that is only half there is left out, or a node
 * would show its id for a moment and a step would be none. */
export function closeJson(part: string): string | null {
  const start = part.indexOf('{');
  if (start === -1) return null;
  const open: string[] = [];
  /** Where it could end so far, and what had to be closed there. */
  let [end, closing] = [-1, ''];
  const here = (i: number) => { end = i; closing = [...open].reverse().join(''); };
  /** After a text or number: in a list it is an entry, at the top a field. */
  const whole = () => open[open.length - 1] === ']' || open.length === 1;
  let quoted = false;
  /** This text is a name: it can't be the last thing. */
  let naming = false;
  for (let i = start; i < part.length; i++) {
    const c = part[i];
    if (quoted) {
      if (c === '\\') i++;
      else if (c === '"') { quoted = false; if (!naming && whole()) here(i + 1); }
      continue;
    }
    if (c === '"') {
      quoted = true;
      // In an object a text is a name unless it follows a colon.
      naming = open[open.length - 1] === '}' && !/:\s*$/.test(part.slice(Math.max(0, i - 12), i));
    } else if (c === '{' || c === '[') { open.push(c === '{' ? '}' : ']'); if (open.length === 1) here(i + 1); }
    else if (c === '}' || c === ']') { open.pop(); here(i + 1); if (open.length === 0) break; }
    else if (/[\d.el]/.test(c) && /[,}\]\s]/.test(part[i + 1] ?? '') && whole()) here(i + 1);
  }
  return end === -1 ? null : part.slice(start, end) + closing;
}

/** A reply that is still being written and has begun a diagram: the words before
 * it, and the diagram as soon as there is something to draw. `undefined` when no
 * diagram has begun. */
export function growingReply(reply: string): { spec: PresentSpec | null; text: string } | undefined {
  const at = /(?:```[a-z0-9]*[ \t]*\r?\n?\s*|^\s*)(?=\{\s*"type"\s*:\s*"([^"]+)")/i.exec(reply);
  if (at === null || !isKindName(at[1])) return undefined;
  const text = reply.slice(0, at.index).trimEnd();
  const json = closeJson(reply.slice(at.index + at[0].length));
  if (json === null) return { spec: null, text };
  try {
    return { spec: validate(JSON.parse(json)), text };
  } catch {
    return { spec: null, text };
  }
}
export const growingSpec = (reply: string): PresentSpec | undefined => growingReply(reply)?.spec ?? undefined;
