// What a translation holds: the shape of English with any text. What it lacks
// is shown in English, so a new text never waits for its translations.
import type { en } from './en';

type Told<T> = T extends string
  ? string
  : T extends (...args: infer A) => string
    ? (...args: A) => string
    : { readonly [K in keyof T]: Told<T[K]> };
type Some<T> = T extends string | ((...args: never[]) => string) | readonly unknown[]
  ? T
  : { readonly [K in keyof T]?: Some<T[K]> };
export type Words = Told<typeof en>;
export type Translation = Some<Words>;

type Tree = { readonly [name: string]: unknown };
const isTree = (v: unknown): v is Tree => typeof v === 'object' && v !== null && !Array.isArray(v);

/** `over` laid on `base`. */
function laid(base: Tree, over: Tree): Tree {
  const all: Record<string, unknown> = { ...base };
  for (const [name, value] of Object.entries(over)) {
    const below = base[name];
    if (value !== undefined) all[name] = isTree(value) && isTree(below) ? laid(below, value) : value;
  }
  return all;
}
export const withEnglish = (english: Words, own: Translation): Words => laid(english, own) as Words;
