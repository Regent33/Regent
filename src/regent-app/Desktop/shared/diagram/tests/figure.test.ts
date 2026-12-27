// Geometry on the paper: words apart from each other and from every point, said
// once, larger on a small card, and never markup.
import { describe, expect, test } from 'bun:test';
import { printOf } from '../draw';
import { validateFigure } from '../figure';
import type { Print } from '../print/press';

const fig = (o: Record<string, unknown>, title = 'A figure') => validateFigure(o, title)!;
const words = (p: Print) => p.pieces.flatMap((x) => x.texts);
const said = (p: Print) => words(p).map((t) => t.text);
const S = (from: string, to: string, more = {}) => ({ kind: 'segment', from, to, ...more });

const triangle = fig({
  points: { A: [0, 0], B: [4, 0], C: [0, 3] },
  shapes: [{ kind: 'polygon', through: ['A', 'B', 'C'] }, S('B', 'C', { label: 'c = 5', highlight: true }), { kind: 'angle', at: 'A', from: 'B', to: 'C', right: true }],
  formula: ['a² + b² = c²'],
}, 'Pythagoras');
// The live "trigonometry" figure: two labels for one side, a side on the x-axis
// among its numbers, a point near the edge.
const trig = fig({
  points: { O: [0, 0], A: [1, 0], B: [1, 0.75] },
  shapes: [S('O', 'B', { label: 'hypotenuse', highlight: true }), { kind: 'label', at: [0.45, 0.45], text: 'hyp' }, S('O', 'A', { label: 'adjacent' }), S('A', 'B', { label: 'opposite' }), { kind: 'angle', at: 'O', from: 'A', to: 'B', label: 'θ' }],
  axes: true, formula: ['sin θ = opposite / hypotenuse'],
});
// The live "derivative" figure: every spot its long tangent label asked for had an axis number on it.
const tangent = fig({
  points: { P: [1, 1], A: [0.4, -0.2], B: [1.6, 2.2] },
  shapes: [{ kind: 'curve', through: [[0, 0], [0.5, 0.25], [1, 1], [1.5, 2.25], [2.1, 4.41]] }, S('A', 'B', { label: 'tangent line, slope 2', highlight: true }), { kind: 'label', at: [1.25, 0.55], text: 'P (1,1)' }],
  axes: true, formula: ['y = x²', "derivative: y' = 2x"],
});

test('each shape is a piece of its own, then the names and the formula', () => {
  const p = printOf(triangle);
  expect(p.pieces.length).toBeGreaterThanOrEqual(4);
  for (const word of ['A', 'B', 'C', 'c = 5', 'a² + b² = c²']) expect(said(p)).toContain(word);
});

test('what a model writes is escaped, never markup', () => {
  const p = printOf(fig({ points: { A: [0, 0], B: [1, 1] }, shapes: [S('A', 'B', { label: '<script>x</script>' })], formula: ['"><img src=x onerror=alert(1)>'] }));
  const svg = p.pieces.map((x) => x.over).join('');
  expect(svg).not.toContain('<script');
  expect(svg).not.toContain('<img');
  expect(svg).toContain('&lt;script&gt;');
});

for (const k of [1, 1.75]) {
  test(`no word sits on another or outside, with letters ${k} as large`, () => {
    for (const f of [trig, tangent]) {
      const p = printOf(f, 760, k);
      const [l, t, w, h] = p.box;
      const all = words(p);
      all.forEach((a, i) => {
        expect([a.text, a.box[0] >= l && a.box[1] >= t && a.box[2] <= l + w && a.box[3] <= t + h]).toEqual([a.text, true]);
        for (const b of all.slice(i + 1)) {
          const hit = a.box[0] < b.box[2] - 1 && b.box[0] < a.box[2] - 1 && a.box[1] < b.box[3] - 1 && b.box[1] < a.box[3] - 1;
          expect([a.text, b.text, hit]).toEqual([a.text, b.text, false]);
        }
      });
    }
  });
}

test('letters grow on a small card, the formula less than the labels', () => {
  const size = (k: number, text: string) => { const b = words(printOf(triangle, 760, k)).find((t) => t.text === text)!.box; return b[3] - b[1]; };
  expect(size(1.5, 'c = 5') / size(1, 'c = 5')).toBeCloseTo(1.5, 1);
  expect(size(1.5, 'a² + b² = c²') / size(1, 'a² + b² = c²')).toBeLessThan(1.4);
});

test('a label that repeats another, or names a named point, is written once', () => {
  const all = said(printOf(fig({
    points: { O: [0, 0], A: [1, 0], B: [1, 1], P: [0.5, 0.5] },
    shapes: [S('O', 'B', { label: 'hypotenuse' }), { kind: 'label', at: [0.4, 0.6], text: 'hyp' }, { kind: 'angle', at: 'O', from: 'A', to: 'B', label: 'θ' }, { kind: 'label', at: [0.5, 0.1], text: 'θ' }, { kind: 'label', at: 'P', text: 'P (0.5, 0.5)' }],
  })));
  expect(all).not.toContain('hyp');
  expect(all.filter((t) => t === 'θ')).toHaveLength(1);
  expect(all).not.toContain('P');
  expect(all).toContain('P (0.5, 0.5)');
});

test('an axis number is never dropped to make room for a side label', () => {
  const all = said(printOf(fig({ points: { O: [0, 0], A: [1, 0], B: [1, 0.75] }, shapes: [S('O', 'A', { label: 'adjacent' })], axes: true })));
  for (const tick of ['0.2', '0.4', '0.6', '0.8']) expect(all).toContain(tick);
});
