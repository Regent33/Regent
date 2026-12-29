// A number line, checked: marked points, intervals with open or closed ends
// (x > 2, -1 <= x < 3, running off to infinity when an end is missing), and hops
// from one number to another (-3 + 5 = 2 as one hop of +5). print/maths draws it.
import { capStr } from './presentCoerce';

export type Hop = { from: number; to: number; label?: string };
export type Span = { from: number | null; to: number | null; closedFrom: boolean; closedTo: boolean; label?: string };
export type NumberLineSpec = {
  type: 'numberline';
  title: string;
  from: number;
  to: number;
  step: number;
  points: { value: number; label?: string }[];
  intervals: Span[];
  hops: Hop[];
};

const CAP = { items: 8, ticks: 25 } as const;

const num = (v: unknown): number | undefined =>
  typeof v === 'number' && Number.isFinite(v) && Math.abs(v) <= 1e6 ? v : undefined;
const list = (v: unknown) => (Array.isArray(v) ? v.slice(0, CAP.items) : []).map((x) => (x ?? {}) as Record<string, unknown>);
const label = (v: unknown) => {
  const l = capStr(v, 24);
  return l ? { label: l } : {};
};

export function validateNumberLine(o: Record<string, unknown>, title: string): NumberLineSpec | null {
  const points = list(o.points).flatMap((p) => (num(p.value ?? p.x) === undefined ? [] : [{ value: num(p.value ?? p.x) as number, ...label(p.label) }]));
  const hops = list(o.hops ?? o.jumps).flatMap((h) => {
    const [from, to] = [num(h.from), num(h.to)];
    return from === undefined || to === undefined ? [] : [{ from, to, ...label(h.label) }];
  });
  const intervals = list(o.intervals ?? o.ranges).flatMap((r) => {
    const [from, to] = [num(r.from) ?? null, num(r.to) ?? null];
    if (from === null && to === null) return [];
    return [{ from, to, closedFrom: r.closedFrom !== false && r.open !== true, closedTo: r.closedTo !== false && r.open !== true, ...label(r.label) }];
  });
  const values = [...points.map((p) => p.value), ...hops.flatMap((h) => [h.from, h.to]), ...intervals.flatMap((r) => [r.from, r.to].filter((v): v is number => v !== null))];
  let from = num(o.from ?? o.min);
  let to = num(o.to ?? o.max);
  if (from === undefined || to === undefined) {
    if (values.length === 0) return null;
    from = Math.floor(Math.min(...values)) - 1;
    to = Math.ceil(Math.max(...values)) + 1;
  }
  if (!(to > from)) return null;
  let step = num(o.step) ?? 1;
  while ((to - from) / step > CAP.ticks) step *= 2;
  if (!(step > 0)) return null;
  return { type: 'numberline', title, from, to, step, points, intervals, hops };
}
