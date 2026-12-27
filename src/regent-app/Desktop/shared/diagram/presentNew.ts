// The diagram kinds added on 24 December 2026: layers, pyramids, streams,
// family trees, overlaps, scales, profiles, icebergs, one number, so many of
// ten, funnels, maps of heat and plans. The same lenient intake and strict caps
// as presentValidate: a broken entry is dropped, nothing left is no diagram.
import { CAP, capStr } from './presentCoerce';

export type Layer = { label: string; detail?: string };
export type Twig = { label: string; children?: Twig[] };
export type Side = { name: string; items: string[]; weight?: number };
export type NewSpec =
  | { type: 'layers' | 'pyramid'; title: string; layers: Layer[] }
  | { type: 'streams'; title: string; flows: { from: string; to: string; value: number }[]; unit?: string }
  | { type: 'tree'; title: string; root: Twig }
  | { type: 'venn'; title: string; sets: { name: string; items: string[] }[]; shared?: string }
  | { type: 'balance'; title: string; left: Side; right: Side }
  | { type: 'radar'; title: string; axes: string[]; series: { name: string; values: number[] }[]; max: number }
  | { type: 'iceberg'; title: string; above: string[]; below: string[] }
  | { type: 'gauge'; title: string; value: number; max: number; unit: string; label?: string }
  | { type: 'waffle'; title: string; value: number; of: number; label?: string }
  | { type: 'funnel'; title: string; steps: { name: string; value: number }[] }
  | { type: 'heatmap'; title: string; rows: string[]; columns: string[]; values: number[][]; unit?: string }
  | { type: 'plan'; title: string; from: number; to: number; ticks: string[]; tasks: { name: string; from: number; to: number; done?: number }[] };

type Raw = Record<string, unknown>;
const MOST = { layers: 8, flows: 14, twigs: 24, deep: 4, items: 6, axes: 8, series: 3, steps: 7, rows: 8, columns: 12, tasks: 10 } as const;

export const rec = (v: unknown): Raw => (v !== null && typeof v === 'object' ? (v as Raw) : {});
export const arr = (v: unknown, most: number): unknown[] => (Array.isArray(v) ? v.slice(0, most) : []);
/** A number, also one written as text ("42", "18 %"). */
export const num = (v: unknown, most = 1e12): number | undefined => {
  const n = typeof v === 'string' && /^\s*-?[\d.,]+\s*%?\s*$/.test(v) ? Number(v.replace(/[,%\s]/g, '')) : v;
  return typeof n === 'number' && Number.isFinite(n) && Math.abs(n) <= most ? n : undefined;
};
/** A name: text, a number, or the `label`, `name` or `title` of an object. */
export const name = (v: unknown, most: number = CAP.label): string | undefined => {
  const o = rec(v);
  return capStr(typeof v === 'number' ? String(v) : typeof v === 'string' ? v : (o.label ?? o.name ?? o.title), most) ?? undefined;
};
export const names = (v: unknown, most: number, long: number = CAP.label): string[] => arr(v, most).flatMap((x) => name(x, long) ?? []);
/** `{ [key]: value }`, or nothing when there is no value. */
export const maybe = <K extends string, T>(key: K, value: T | undefined) => (value === undefined ? {} : { [key]: value }) as { [P in K]?: T };

function layers(v: unknown): Layer[] {
  return arr(v, MOST.layers).flatMap((l) => {
    const label = name(l);
    return label === undefined ? [] : [{ label, ...maybe('detail', name(rec(l).detail ?? rec(l).description)) }];
  });
}

function twig(v: unknown, deep: number, left: { n: number }): Twig | undefined {
  const label = name(v, 60);
  if (label === undefined || left.n <= 0) return undefined;
  left.n -= 1;
  const o = rec(v);
  const children = deep >= MOST.deep ? [] : arr(o.children ?? o.reports ?? o.items, 8).flatMap((c) => twig(c, deep + 1, left) ?? []);
  return { label, ...(children.length > 0 ? { children } : {}) };
}

function side(v: unknown, fallback: string): Side | undefined {
  const o = rec(v);
  const items = names(Array.isArray(v) ? v : (o.items ?? o.points), MOST.items);
  if (items.length === 0) return undefined;
  return { name: (Array.isArray(v) ? undefined : name(v, 60)) ?? fallback, items, ...maybe('weight', num(o.weight)) };
}

const valued = (v: unknown, most: number) =>
  arr(v, most).flatMap((s) => {
    const [n, value] = [name(s, 60), num(rec(s).value ?? rec(s).count)];
    return n === undefined || value === undefined || value < 0 ? [] : [{ name: n, value }];
  });

/** Rows of numbers, all as long as there are columns; `undefined` when none fits. */
export function table(o: Raw, rowsMost: number, columnsMost: number): { rows: string[]; columns: string[]; values: number[][] } | undefined {
  const rows = names(o.rows, rowsMost, 24);
  const columns = names(o.columns, columnsMost, 16);
  const values = rows.map((_, j) => columns.map((__, i) => num(arr(arr(o.values, rowsMost)[j], columnsMost)[i]) ?? 0));
  return rows.length > 0 && columns.length > 0 && Array.isArray(o.values) ? { rows, columns, values } : undefined;
}

/** One of the newer kinds, by its normalized name; `null` for any other. */
export function validateNew(type: string, o: Raw, title: string): NewSpec | null {
  const unit = maybe('unit', capStr(o.unit, 24) ?? undefined);
  switch (type) {
    case 'layers':
    case 'stack':
    case 'pyramid': {
      const all = layers(o.layers ?? o.levels ?? o.items);
      return all.length < 2 ? null : { type: type === 'pyramid' ? 'pyramid' : 'layers', title, layers: all };
    }
    case 'streams':
    case 'sankey': {
      const flows = arr(o.flows ?? o.links, MOST.flows).flatMap((f) => {
        const [from, to, value] = [name(rec(f).from ?? rec(f).source, 40), name(rec(f).to ?? rec(f).target, 40), num(rec(f).value)];
        return from === undefined || to === undefined || from === to || value === undefined || value <= 0 ? [] : [{ from, to, value }];
      });
      return flows.length === 0 ? null : { type: 'streams', title, flows, ...unit };
    }
    case 'tree':
    case 'orgchart':
    case 'familytree': {
      const root = twig(o.root ?? o, 1, { n: MOST.twigs });
      return root?.children === undefined ? null : { type: 'tree', title, root };
    }
    case 'venn':
    case 'overlap': {
      const sets = arr(o.sets ?? o.circles, 3).flatMap((s) => {
        const n = name(s, 60);
        return n === undefined ? [] : [{ name: n, items: names(rec(s).items, 4) }];
      });
      return sets.length < 2 ? null : { type: 'venn', title, sets, ...maybe('shared', name(o.shared, 80)) };
    }
    case 'balance':
    case 'scales':
    case 'proscons': {
      const [left, right] = [side(o.left ?? o.pros, 'For'), side(o.right ?? o.cons, 'Against')];
      return left === undefined || right === undefined ? null : { type: 'balance', title, left, right };
    }
    case 'radar':
    case 'profile': {
      const axes = names(o.axes, MOST.axes, 24);
      const series = arr(o.series ?? o.items, MOST.series).flatMap((s) => {
        const values = arr(rec(s).values, MOST.axes).map((v) => Math.max(0, num(v) ?? 0));
        return values.length < axes.length ? [] : [{ name: name(s, 40) ?? '', values: values.slice(0, axes.length) }];
      });
      const top = Math.max(1e-9, ...series.flatMap((s) => s.values));
      const max = num(o.max);
      return axes.length < 3 || series.length === 0 ? null : { type: 'radar', title, axes, series, max: max !== undefined && max >= top ? max : top <= 10 && top > 5 ? 10 : top };
    }
    case 'iceberg': {
      const [above, below] = [names(o.above ?? o.visible, 3, 80), names(o.below ?? o.hidden, MOST.steps, 80)];
      return above.length === 0 || below.length === 0 ? null : { type: 'iceberg', title, above, below };
    }
    case 'gauge':
    case 'number': {
      const value = num(o.value);
      const max = num(o.max) ?? 100;
      if (value === undefined || value < 0 || max <= 0) return null;
      return { type: 'gauge', title, value, max: Math.max(max, value), unit: capStr(o.unit, 24) ?? (o.max === undefined ? '%' : ''), ...maybe('label', name(o.label, 80)) };
    }
    case 'waffle': {
      const [value, of] = [num(o.value), num(o.of ?? o.max) ?? 100];
      if (value === undefined || value < 0 || of < 2 || of > 100) return null;
      return { type: 'waffle', title, value: Math.min(of, Math.round(value)), of: Math.round(of), ...maybe('label', name(o.label, 80)) };
    }
    case 'funnel': {
      const steps = valued(o.steps ?? o.stages ?? o.items, MOST.steps);
      return steps.length < 2 || steps.every((s) => s.value === 0) ? null : { type: 'funnel', title, steps };
    }
    case 'heatmap':
    case 'heat': {
      const all = table(o, MOST.rows, MOST.columns);
      return all === undefined ? null : { type: 'heatmap', title, ...all, ...unit };
    }
    case 'plan':
    case 'gantt':
    case 'schedule': {
      const tasks = arr(o.tasks ?? o.items, MOST.tasks).flatMap((t) => {
        const [n, from, to] = [name(t, 60), num(rec(t).from ?? rec(t).start), num(rec(t).to ?? rec(t).end)];
        const done = num(rec(t).done);
        return n === undefined || from === undefined || to === undefined || to <= from ? [] : [{ name: n, from, to, ...maybe('done', done && Math.min(1, done > 1 ? done / 100 : done)) }];
      });
      if (tasks.length === 0) return null;
      const from = Math.min(num(o.from) ?? Infinity, ...tasks.map((t) => t.from));
      const to = Math.max(num(o.to) ?? -Infinity, ...tasks.map((t) => t.to));
      return { type: 'plan', title, from, to, ticks: names(o.ticks, 14, 16), tasks };
    }
    default:
      return null;
  }
}
