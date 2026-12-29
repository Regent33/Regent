// What a diagram says for school: machines and classes, charts, squares and
// tables, molecules, fractions, number lines and worked steps, from a model's
// JSON to the words on the paper.
import { describe, expect, test } from 'bun:test';
import { printOf } from '../draw';
import { atomsOf } from '../elements';
import { extractPresentSpec } from '../presentSpec';
import { STRIDE, TONES } from '../print/press';

const spec = (json: unknown) => extractPresentSpec('```json\n' + JSON.stringify(json) + '\n```').spec;
const shown = (json: unknown) => { const s = spec(json); expect(s).not.toBeNull(); return printOf(s as Parameters<typeof printOf>[0]); };
const said = (json: unknown) => shown(json).pieces.flatMap((p) => p.texts.map((t) => t.text));
const has = (json: unknown, all: readonly string[]) => { const got = said(json); for (const one of all) expect(got).toContain(one); };

test('a state machine drops a way that leads nowhere', () => {
  const s = spec({ type: 'state', title: 'Light', states: ['Red', 'Green', 'Yellow'], transitions: [{ from: 'Red', to: 'Green', label: 'timer' }, { from: 'Green', to: 'Yellow' }, { from: 'Ghost', to: 'Red' }], finals: ['Yellow'] });
  expect(s).toMatchObject({ type: 'state', finals: ['Yellow'] });
  expect(s?.type === 'state' && s.transitions).toHaveLength(2);
  has(s, ['Red', 'Green', 'Yellow', 'timer']);
});

test('a class shows its methods with brackets, and "extends" is inheritance', () => {
  const json = { type: 'class', title: 'Pets', classes: [{ name: 'Animal', fields: ['name'], methods: ['speak()'] }, { name: 'Dog', methods: ['fetch'] }], links: [{ from: 'Dog', to: 'Animal', kind: 'extends' }] };
  expect(spec(json)).toMatchObject({ links: [{ from: 'Dog', to: 'Animal', kind: 'inherits' }] });
  has(json, ['Animal', 'name', 'speak()', 'fetch()']);
});

test('columns and lines carry their names, values and unit', () => {
  has({ type: 'bar', title: 'Rain', unit: 'mm', bars: [{ label: 'Jan', value: 10 }, { label: 'Feb', value: 20 }] }, ['Jan', 'Feb', '10', '20', 'mm']);
  expect(spec({ type: 'line chart', title: 'T', data: [{ x: 'a', y: 1 }, { x: 'b', y: 3 }] })).toMatchObject({ type: 'bar', line: true });
});

test('a Punnett square and a truth table, with what a model writes escaped', () => {
  const p = shown({ type: 'punnett', title: 'Bb x Bb', columns: ['B', 'b'], rows: [{ label: 'B', cells: ['BB', 'Bb'] }, { label: '<b>', cells: ['Bb', 'bb'] }] });
  expect(p.pieces.map((x) => x.over).join('')).toContain('&lt;b&gt;');
  has({ type: 'truth table', title: 'AND', columns: ['A', 'B', 'A AND B'], rows: [[0, 0, 0], [1, 1, 1]] }, ['A AND B', '1', '0']);
});

test('a molecule shows its elements and never the ids of its atoms', () => {
  const all = said({ type: 'molecule', title: 'Carbon dioxide', formula: 'CO2', atoms: [{ id: 'o1', element: 'O', x: -1, y: 0 }, { id: 'c', element: 'C', x: 0, y: 0 }, { id: 'o2', element: 'O', x: 1, y: 0 }], bonds: [{ from: 'o1', to: 'c', order: 2 }, { from: 'c', to: 'o2', order: 2 }] });
  expect(all.filter((t) => t === 'O')).toHaveLength(2);
  expect(all).not.toContain('o1');
});

test('atoms are counted through brackets, so a reaction can say if it balances', () => {
  expect(Object.fromEntries(atomsOf('Ca(OH)2'))).toEqual({ Ca: 1, O: 2, H: 2 });
  expect(Object.fromEntries(atomsOf('C6H12O6'))).toEqual({ C: 6, H: 12, O: 6 });
});

describe('fractions, number lines, steps', () => {
  test('a zero or giant denominator is no fraction', () => {
    for (const f of ['1/0', '1/1000']) expect(spec({ type: 'fraction', title: 'x', fractions: [f] })).toBeNull();
  });
  test('five thirds are filled five thirds as much as one whole beside them', () => {
    for (const shape of ['circle', 'bar']) {
      const { pieces } = shown({ type: 'fraction', title: 'x', fractions: ['5/3', '3/3'], shape });
      const filled = pieces.map((p) => { let n = 0; for (let i = 3; i < p.dots.length; i += STRIDE) if (TONES[p.dots[i]] === 'sea') n++; return n; });
      expect(Math.abs(filled[0] / filled[1] - 5 / 3)).toBeLessThan(0.25);
    }
  });
  test('a hop is written with its change, and the line is as long as it needs', () => {
    const json = { type: 'numberline', title: '-3 + 5', hops: [{ from: -3, to: 2 }] };
    expect(spec(json)).toMatchObject({ from: -4, to: 3 });
    expect(said(json)).toContain('+5');
  });
  test('an inequality runs off the line on its open side', () => {
    expect(spec({ type: 'number line', title: 'x > 2', from: -1, to: 6, intervals: [{ from: 2, closedFrom: false, label: 'x > 2' }] })).toMatchObject({ type: 'numberline', intervals: [{ from: 2, to: null, closedFrom: false }] });
  });
  test('steps say what was done; one without an expression is none', () => {
    has({ type: 'steps', title: 'Solve', steps: [{ expr: '2x + 3 = 11' }, { expr: '2x = 8', note: 'subtract 3 from both sides' }, { expr: 'x = 4', note: 'divide by 2' }] }, ['subtract 3 from both sides', 'divide by 2']);
    expect(spec({ type: 'steps', title: 'x', steps: [{ note: 'think' }] })).toBeNull();
  });
});
