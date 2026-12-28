// Charts beyond columns and shares: what a model writes for each.
import { branch, flag, list, number, or, shape, text } from '../read';

const valued = shape({ name: text(40), value: number() }, { value: ['size', 'count'] });
const many = shape({ columns: list(text(14), 12), series: list(shape({ name: text(30), values: list(number(0), 12) }), 5), unit: or(text(16), '') });

export const CHARTS = {
  stacked: many,
  grouped: many,
  areas: many,
  bubble: shape({ bubbles: list(shape({ name: text(24), x: number(), y: number(), size: number(0) }), 14), x: or(text(30), ''), y: or(text(30), '') }, { bubbles: ['points', 'items'] }),
  treemap: shape({ items: list(valued, 14, 2), unit: or(text(12), '') }),
  sunburst: shape({ root: branch(3, 40) }),
  slope: shape({ from: text(20), to: text(20), items: list(shape({ name: text(28), a: number(), b: number() }, { a: ['from', 'before'], b: ['to', 'after'] }), 8), unit: or(text(12), '') }),
  waterfall: shape({ steps: list(valued, 10, 2), total: or(text(20), 'Total'), unit: or(text(12), '') }, { steps: ['items'] }),
  candles: shape({ days: list(shape({ name: text(12), open: number(), high: number(), low: number(), close: number() }), 24, 2), unit: or(text(12), '') }),
  ranking: shape({ items: list(valued, 12, 2), unit: or(text(16), '') }),
  calendar: shape({ month: text(10), marks: or(list(shape({ day: number(1, 31), label: or(text(24), '') }), 31), []) }),
  relations: shape({ names: list(text(24), 10, 3), links: list(shape({ a: text(24), b: text(24), value: or(number(0), 1) }, { a: ['from'], b: ['to'] }), 24) }),
  dayring: shape({ parts: list(shape({ name: text(24), from: number(0, 24), to: number(0, 24) }), 10) }, { parts: ['items'] }),
  ranges: shape({ items: list(shape({ name: text(28), from: number(), to: number() }, { from: ['low', 'min'], to: ['high', 'max'] }), 12), unit: or(text(12), '') }),
};
export const COMPUTING = {
  tables: shape({ tables: list(shape({ name: text(24), fields: list(text(30), 8, 0) }, { fields: ['columns'] }), 8), links: or(list(shape({ from: text(24), to: text(24), kind: or(text(8), '1:n') }), 12), []) }, { tables: ['entities'] }),
  system: shape({ groups: list(shape({ name: text(28), parts: list(text(28), 5) }, { parts: ['nodes', 'items'] }), 5), links: or(list(shape({ from: text(28), to: text(28), label: or(text(24), '') }), 14), []) }),
  git: shape({ commits: list(shape({ branch: or(text(20), 'main'), label: or(text(28), ''), merge: or(text(20), '') }, { merge: ['from'] }), 16) }),
  array: shape({ values: list(text(8), 14), marks: or(list(shape({ index: number(0, 13), label: text(14) }), 5), []), sorted: or(flag, false) }),
  bits: shape({ number: number(0, 65535) }, { number: ['value'] }),
  neural: shape({ layers: list(number(1, 8), 6, 2), names: or(list(text(20), 6), []) }),
  sorting: shape({ values: list(number(0), 16, 3) }),
  files: shape({ root: branch(5, 30) }),
};
