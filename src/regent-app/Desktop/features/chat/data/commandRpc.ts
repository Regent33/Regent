// What every chat slash command shares: a deacon call that throws its error
// message, and the small renderers for its answer. Split from localCommands
// (file-size rule).
import { deaconRequest } from '@/shared/infrastructure/rpc/client';

export type Row = Record<string, unknown>;

export const str = (v: unknown): string => (typeof v === 'string' ? v : '');
export const rows = (v: unknown): Row[] =>
  Array.isArray(v) ? v.filter((x): x is Row => typeof x === 'object' && x !== null) : [];

/** `message_count` → `message count`. */
const words = (name: string): string => name.replace(/_/g, ' ');
const LONGEST = 400;

function short(v: unknown): string {
  const text = typeof v === 'number' ? v.toLocaleString() : String(v);
  return text.length > LONGEST ? `${text.slice(0, LONGEST)}…` : text;
}

/** An answer of the engine as a list a person can read: each thing by its
 * name, what is empty left out. */
export function listOf(v: unknown, depth = 0): string {
  const pad = '  '.repeat(depth);
  const nothing = (x: unknown): boolean => x === null || x === undefined || x === '' || (typeof x === 'object' && Object.keys(x).length === 0);
  if (typeof v !== 'object' || v === null) return short(v);
  if (Array.isArray(v)) {
    return v
      .map((x: unknown) => {
        if (typeof x !== 'object' || x === null) return `${pad}- ${short(x)}`;
        const { name, title, id, ...rest } = x as Row;
        const head = [name, title, id].find((h) => typeof h === 'string' && h !== '');
        const more = listOf(rest, depth + 1);
        return head === undefined ? `${pad}-\n${more}` : `${pad}- **${short(head)}**${more === '' ? '' : `\n${more}`}`;
      })
      .join('\n');
  }
  return Object.entries(v)
    .filter(([, x]) => !nothing(x))
    .map(([name, x]) => (typeof x === 'object' ? `${pad}- ${words(name)}\n${listOf(x, depth + 1)}` : `${pad}- ${words(name)}: ${short(x)}`))
    .join('\n');
}

export async function call(method: string, params: Record<string, unknown> = {}): Promise<unknown> {
  const r = await deaconRequest(method, params);
  if (!r.ok) throw new Error(r.error.message);
  return r.value;
}
