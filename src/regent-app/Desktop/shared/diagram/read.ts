// Reads what a model wrote into something that can be drawn: every field has a
// reader that is lenient about how it is written and strict about how much there
// is. A list drops its broken entries; a field that is missing and has nothing to
// stand in for it makes the whole thing no diagram.
import { capStr } from './presentCoerce';

export const NO = Symbol('unreadable');
type No = typeof NO;
export type Reader<T> = (v: unknown) => T | No;
export type Read<R> = R extends Reader<infer T> ? T : never;
type Raw = Record<string, unknown>;
const rec = (v: unknown): Raw => (v !== null && typeof v === 'object' ? (v as Raw) : {});

/** Text; of an object its `label`, `name`, `title` or `text`. */
export const text = (most = 60): Reader<string> => (v) => {
  const o = rec(v);
  return capStr(typeof v === 'number' ? String(v) : typeof v === 'string' ? v.slice(0, most) : (o.label ?? o.name ?? o.title ?? o.text), most) ?? NO;
};
/** A number, also one written as text ("42", "18 %"), kept within its bounds. */
export const number = (low = -1e12, high = 1e12): Reader<number> => (v) => {
  const n = typeof v === 'string' && /^\s*[-+−]?[\d.,]+\s*%?\s*$/.test(v) ? Number(v.replace('−', '-').replace(/[,%\s]/g, '')) : v;
  return typeof n === 'number' && Number.isFinite(n) ? Math.min(high, Math.max(low, n)) : NO;
};
export const flag: Reader<boolean> = (v) => v === true || v === 1 || v === '1' || v === 'true';
/** One of a few words, else the first. */
export const oneOf = <const T extends string>(...words: readonly T[]): Reader<T> => (v) =>
  words.find((w) => typeof v === 'string' && v.toLowerCase().trim().startsWith(w)) ?? words[0];
/** May be missing. */
export const maybe = <T>(read: Reader<T>): Reader<T | undefined> => (v) => {
  const got = v === undefined || v === null ? NO : read(v);
  return got === NO ? undefined : got;
};
/** What stands in when it is missing. */
export const or = <T>(read: Reader<T>, instead: T): Reader<T> => (v) => {
  const got = v === undefined || v === null ? NO : read(v);
  return got === NO ? instead : got;
};
export const list = <T>(read: Reader<T>, most: number, least = 1): Reader<T[]> => (v) => {
  const all = (Array.isArray(v) ? v : []).slice(0, most).map(read).filter((x): x is T => x !== NO);
  return all.length < least ? NO : all;
};
/** Names and what stands behind each: { a: 1, b: 2 }. */
export const table = <T>(read: Reader<T>, most: number): Reader<Record<string, T>> => (v) => {
  const all = Object.entries(rec(v)).slice(0, most).map(([k, x]) => [k.slice(0, 24), read(x)] as const).filter((e): e is readonly [string, T] => e[1] !== NO);
  return all.length === 0 ? NO : Object.fromEntries(all);
};
/** Two numbers that are a range, the smaller one first. */
export const range = (low = -1e6, high = 1e6): Reader<[number, number]> => (v) => {
  const [a, b] = (Array.isArray(v) ? v : [rec(v).from ?? rec(v).min, rec(v).to ?? rec(v).max]).map(number(low, high));
  return typeof a !== 'number' || typeof b !== 'number' || a === b ? NO : [Math.min(a, b), Math.max(a, b)];
};
/** An object with these fields; `also` lists other names a model may use for one. */
export const shape = <F extends Record<string, Reader<unknown>>>(fields: F, also: { readonly [K in keyof F]?: readonly string[] } = {}): Reader<{ [K in keyof F]: Read<F[K]> }> => (v) => {
  // A bare text or list stands for the first field.
  const first = Object.keys(fields)[0];
  const o = typeof v === 'string' || typeof v === 'number' ? { [first]: v } : rec(v);
  const out: Raw = {};
  for (const key of Object.keys(fields)) {
    const got = fields[key](o[key] ?? also[key]?.map((k) => o[k]).find((x) => x !== undefined));
    if (got === NO) return NO;
    if (got !== undefined) out[key] = got;
  }
  return out as { [K in keyof F]: Read<F[K]> };
};
/** Reads one more check on top: `false` makes it unreadable. */
export const when = <T>(read: Reader<T>, fine: (v: T) => boolean): Reader<T> => (v) => {
  const got = read(v);
  return got === NO || !fine(got) ? NO : got;
};
export const readOr = <T>(read: Reader<T>, v: unknown): T | null => {
  const got = read(v);
  return got === NO ? null : got;
};

export interface Branch { label: string; value?: number; children: Branch[] }
/** A tree of names, some levels deep and with so many names in all. */
export const branch = (deep: number, most: number): Reader<Branch> => (v) => {
  let left = most;
  const walk = (x: unknown, level: number): Branch | No => {
    const label = text(60)(x);
    if (label === NO || left <= 0) return NO;
    left -= 1;
    const o = rec(x);
    const kids = level >= deep ? [] : (Array.isArray(o.children ?? o.items ?? o.then) ? ((o.children ?? o.items ?? o.then) as unknown[]) : []);
    const value = number(0)(o.value ?? o.size ?? o.chance);
    return { label, ...(value === NO ? {} : { value }), children: kids.slice(0, 12).map((k) => walk(k, level + 1)).filter((k): k is Branch => k !== NO) };
  };
  return walk(v, 1);
};
