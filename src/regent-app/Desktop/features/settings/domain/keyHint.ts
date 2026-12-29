// An API key row's sub-label: what the key usually looks like and where to get
// one. The data (prefix shape, keys page) comes from the deacon's one table on
// ProviderKind, through env.list; only the words live here.
import { t } from '@/shared/i18n/t';

export interface KeyHint {
  readonly shape?: string;
  readonly url?: string;
}

export function toKeyHint(value: unknown): KeyHint | undefined {
  if (typeof value !== 'object' || value === null) return undefined;
  const v = value as Record<string, unknown>;
  const shape = typeof v.shape === 'string' ? v.shape : undefined;
  // Only ever an https link: the row opens it in the browser.
  const url = typeof v.url === 'string' && v.url.startsWith('https://') ? v.url : undefined;
  return { shape, url };
}

/** Doesn't begin like this provider's keys: pasted into the wrong row, or not a
 * key at all. A shape is `sk-ant-…`. */
export function oddKey(key: { readonly name: string; readonly hint?: KeyHint }, typed: string): boolean {
  const start = key.hint?.shape?.split('…')[0] ?? '';
  return start !== '' && !typed.trim().startsWith(start);
}

export function keyHintLine(key: {
  readonly name: string;
  readonly group: string;
  readonly hint?: KeyHint;
}): { text: string; url?: string } | undefined {
  const w = t().settings.localModels.keys;
  const note = w.notes[key.name];
  const url = key.hint?.url;
  const withUrl = (text: string) => (url === undefined ? { text } : { text, url });
  if (note !== undefined) return withUrl(note);
  if (key.hint === undefined) return undefined;
  if (key.group === 'local') return withUrl(w.local);
  return withUrl(key.hint.shape === undefined ? w.noPrefix : w.looksLike(key.hint.shape));
}
