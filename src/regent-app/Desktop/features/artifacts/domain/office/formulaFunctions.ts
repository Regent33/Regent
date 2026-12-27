// The functions a formula may use, worked out as Excel does.
import type { Value } from './numberFormat';

/** What Excel itself shows in the cell: `#DIV/0!`. */
export class Failed extends Error {}

/** One value, or those of an area, row by row. */
export type Result = Value | undefined | (Value | undefined)[][];
export type Step = () => Result;

export const one = (r: Result): Value | undefined => (Array.isArray(r) ? r[0]?.[0] : r);
const list = (r: Result): (Value | undefined)[] => (Array.isArray(r) ? r.flat() : [r]);
export function number(r: Result): number {
  const v = one(r);
  const n = v === undefined || v === '' ? 0 : typeof v === 'boolean' ? Number(v) : Number(v);
  if (Number.isNaN(n)) throw new Failed('#VALUE!');
  return n;
}
const numbers = (args: readonly Result[]) =>
  args.flatMap((r) => (Array.isArray(r) ? list(r).filter((v): v is number => typeof v === 'number') : [number(r)]));
export const text = (r: Result) => {
  const v = one(r);
  return v === true ? 'TRUE' : v === false ? 'FALSE' : String(v ?? '');
};
const yes = (r: Result) => {
  const v = one(r);
  return typeof v === 'string' ? v.toUpperCase() === 'TRUE' : Boolean(v);
};
const sum = (all: readonly number[]) => all.reduce((a, b) => a + b, 0);
const most = (all: readonly number[], pick: (a: number, b: number) => number) => (all.length === 0 ? 0 : all.reduce((a, b) => pick(a, b)));
const mean = (all: readonly number[]) => {
  if (all.length === 0) throw new Failed('#DIV/0!');
  return sum(all) / all.length;
};
const rounded = (n: number, places: number, how: (x: number) => number) => {
  const by = 10 ** places;
  return (Math.sign(n) * how(Number((Math.abs(n) * by).toPrecision(15)))) / by;
};

export function compare(a: Value | undefined, sign: string, b: Value | undefined): boolean {
  const [x, y] = [a ?? (typeof b === 'string' ? '' : 0), b ?? (typeof a === 'string' ? '' : 0)].map((v) =>
    typeof v === 'string' ? v.toLowerCase() : v,
  ) as [Value, Value];
  const order = typeof x === typeof y ? (x < y ? -1 : x > y ? 1 : 0) : typeof x === 'number' ? -1 : 1;
  return { '=': order === 0, '<>': order !== 0, '<': order < 0, '>': order > 0, '<=': order <= 0, '>=': order >= 0 }[sign]!;
}
/** A test as SUMIF takes it: `">100"`, `"Rent"`, `5`. */
function fits(test: Value | undefined): (v: Value | undefined) => boolean {
  const [, sign = '=', rest = ''] = /^(<=|>=|<>|[<>=])?([^]*)$/.exec(String(test ?? '')) ?? [];
  const to: Value = rest !== '' && !Number.isNaN(Number(rest)) ? Number(rest) : rest;
  const wild =
    typeof to === 'string' && /[*?]/.test(to)
      ? new RegExp(
          `^${to
            .replace(/[.+^${}()|[\]\\]/g, '\\$&')
            .replace(/\*/g, '.*')
            .replace(/\?/g, '.')}$`,
          'i',
        )
      : undefined;
  return (v) =>
    wild === undefined ? (typeof v === typeof to || sign === '<>') && compare(v, sign, to) : wild.test(String(v ?? '')) === (sign !== '<>');
}
function chosen(args: Result[]): number[] {
  const test = fits(one(args[1]));
  const values = list(args[2] ?? args[0]);
  return list(args[0]).flatMap((v, i) => (test(v) && typeof values[i] === 'number' ? [values[i] as number] : []));
}
function find(args: Result[]): Value | undefined {
  const [table, wanted] = [args[1] as (Value | undefined)[][], one(args[0])];
  const exact = args[3] !== undefined && !yes(args[3]);
  const row = exact
    ? table.find((r) => compare(r[0], '=', wanted))
    : table.findLast((r) => r[0] !== undefined && compare(r[0], '<=', wanted));
  if (row === undefined) throw new Failed('#N/A');
  return row[number(args[2]) - 1];
}

export const FUNCTIONS: Record<string, (args: Result[]) => Result> = {
  SUM: (a) => sum(numbers(a)),
  PRODUCT: (a) => numbers(a).reduce((x, y) => x * y, 1),
  AVERAGE: (a) => mean(numbers(a)),
  MIN: (a) => most(numbers(a), Math.min),
  MAX: (a) => most(numbers(a), Math.max),
  COUNT: (a) => a.flatMap(list).filter((v) => typeof v === 'number').length,
  COUNTA: (a) => a.flatMap(list).filter((v) => v !== undefined).length,
  COUNTBLANK: (a) => list(a[0]).filter((v) => v === undefined || v === '').length,
  MEDIAN: (a) => {
    const all = numbers(a).sort((x, y) => x - y);
    return mean(all.slice(Math.ceil(all.length / 2) - 1, Math.floor(all.length / 2) + 1));
  },
  AND: (a) => a.flatMap(list).every((v) => v === undefined || yes(v)),
  OR: (a) => a.flatMap(list).some((v) => v !== undefined && yes(v)),
  NOT: (a) => !yes(a[0]),
  TRUE: () => true,
  FALSE: () => false,
  ROUND: (a) => rounded(number(a[0]), number(a[1]), Math.round),
  ROUNDUP: (a) => rounded(number(a[0]), number(a[1]), Math.ceil),
  ROUNDDOWN: (a) => rounded(number(a[0]), number(a[1]), Math.floor),
  INT: (a) => Math.floor(number(a[0])),
  ABS: (a) => Math.abs(number(a[0])),
  SQRT: (a) => Math.sqrt(number(a[0])),
  POWER: (a) => number(a[0]) ** number(a[1]),
  MOD: (a) => {
    const by = number(a[1]);
    if (by === 0) throw new Failed('#DIV/0!');
    return number(a[0]) - by * Math.floor(number(a[0]) / by);
  },
  SUMIF: (a) => sum(chosen(a)),
  AVERAGEIF: (a) => mean(chosen(a)),
  COUNTIF: (a) => list(a[0]).filter(fits(one(a[1]))).length,
  SUMPRODUCT: (a) =>
    sum(list(a[0]).map((_, i) => a.reduce<number>((n, r) => n * (typeof list(r)[i] === 'number' ? (list(r)[i] as number) : 0), 1))),
  VLOOKUP: find,
  CONCATENATE: (a) => a.map(text).join(''),
  CONCAT: (a) => a.flatMap(list).map(text).join(''),
  LEN: (a) => text(a[0]).length,
  UPPER: (a) => text(a[0]).toUpperCase(),
  LOWER: (a) => text(a[0]).toLowerCase(),
  TRIM: (a) => text(a[0]).trim().replace(/ +/g, ' '),
  PMT: (a) => {
    const [rate, n, now, later = 0] = a.map(number) as [number, number, number, number?];
    return rate === 0 ? -(now + later) / n : (-rate * (now * (1 + rate) ** n + later)) / ((1 + rate) ** n - 1);
  },
};
/** Only what is needed of them is worked out. */
export const LAZY: Record<string, (steps: Step[]) => Result> = {
  IF: (s) => (yes(s[0]!()) ? (s[1]?.() ?? 0) : s[2] === undefined ? false : (s[2]() ?? 0)),
  IFERROR: (s) => {
    try {
      return s[0]!();
    } catch (e) {
      if (e instanceof Failed) return s[1]?.() ?? '';
      throw e;
    }
  },
};
