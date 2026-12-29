import { describe, expect, test } from 'bun:test';
import { fitFigure, validateFigure } from './figure';

const triangle = {
  type: 'figure',
  title: 'Pythagorean theorem',
  points: { A: [0, 0], B: [4, 0], C: [0, 3] },
  shapes: [
    { kind: 'polygon', through: ['A', 'B', 'C'] },
    { kind: 'segment', from: 'A', to: 'B', label: 'b = 4' },
    { kind: 'segment', from: 'B', to: 'C', label: 'c = 5', highlight: true },
    { kind: 'angle', at: 'A', from: 'B', to: 'C', right: true },
  ],
  formula: ['a² + b² = c²', '3² + 4² = 5²'],
};

describe('validateFigure', () => {
  test('keeps a well-formed figure', () => {
    const f = validateFigure(triangle, 'Pythagorean theorem');
    expect(f?.points.C).toEqual([0, 3]);
    expect(f?.shapes.map((s) => s.kind)).toEqual(['polygon', 'segment', 'segment', 'angle']);
    expect(f?.shapes[2]).toMatchObject({ label: 'c = 5', highlight: true });
    expect(f?.formula).toEqual(['a² + b² = c²', '3² + 4² = 5²']);
    expect(f?.axes).toBe(false);
  });

  test('takes points as a list too, and a single formula string', () => {
    const f = validateFigure(
      {
        points: [{ name: 'O', x: 0, y: 0 }, { id: 'P', x: 2, y: 1 }],
        shapes: [{ kind: 'segment', from: 'O', to: 'P' }],
        formula: 'slope = 1/2',
        axes: true,
      },
      't',
    );
    expect(f?.points).toEqual({ O: [0, 0], P: [2, 1] });
    expect(f?.formula).toEqual(['slope = 1/2']);
    expect(f?.axes).toBe(true);
  });

  test('a shape naming a missing or broken point is dropped, not the figure', () => {
    const f = validateFigure(
      {
        points: { A: [0, 0], B: [1, 1], Z: [Number.NaN, 0], F: [1e9, 0] },
        shapes: [
          { kind: 'segment', from: 'A', to: 'B' },
          { kind: 'segment', from: 'A', to: 'Q' },
          { kind: 'segment', from: 'A', to: 'Z' },
          { kind: 'segment', from: 'A', to: 'F' },
          { kind: 'teleport', from: 'A' },
        ],
      },
      't',
    );
    expect(f?.shapes).toHaveLength(1);
  });

  test('nothing drawable, or too much of it, is no figure', () => {
    expect(validateFigure({ points: { A: [0, 0] }, shapes: [] }, 't')).toBeNull();
    const many = Object.fromEntries(Array.from({ length: 17 }, (_, i) => [`P${i}`, [i, i]]));
    expect(validateFigure({ points: many, shapes: [{ kind: 'label', at: 'P0', text: 'x' }] }, 't')).toBeNull();
  });

  test('a curve is sampled points, capped, never an expression to run', () => {
    const through = Array.from({ length: 100 }, (_, i) => [i / 10, (i / 10) ** 2]);
    const f = validateFigure({ shapes: [{ kind: 'curve', through }], axes: true }, 'y = x²');
    const curve = f?.shapes[0];
    expect(curve?.kind).toBe('curve');
    if (curve?.kind === 'curve') expect(curve.through).toHaveLength(64);
    expect(validateFigure({ shapes: [{ kind: 'curve', expr: 'x**2' }] }, 't')).toBeNull();
  });
});

describe('fitFigure', () => {
  test('fits the figure inside the stage with y up', () => {
    const f = validateFigure(triangle, 't')!;
    const fit = fitFigure(f, { width: 600, height: 400 }, 40);
    const [ax, ay] = fit.toStage([0, 0]);
    const [cx, cy] = fit.toStage([0, 3]);
    expect(cy).toBeLessThan(ay); // up in math is up on screen
    expect(cx).toBeCloseTo(ax);
    for (const p of Object.values(f.points)) {
      const [x, y] = fit.toStage(p);
      expect(x).toBeGreaterThanOrEqual(40 - 1e-9);
      expect(x).toBeLessThanOrEqual(560 + 1e-9);
      expect(y).toBeGreaterThanOrEqual(40 - 1e-9);
      expect(y).toBeLessThanOrEqual(360 + 1e-9);
    }
  });

  test('keeps proportions: a 3-4-5 triangle is not stretched', () => {
    const f = validateFigure(triangle, 't')!;
    const fit = fitFigure(f, { width: 900, height: 300 }, 20);
    const [ax] = fit.toStage([0, 0]);
    const [bx] = fit.toStage([4, 0]);
    const [, cy] = fit.toStage([0, 3]);
    const [, ay] = fit.toStage([0, 0]);
    expect((bx - ax) / (ay - cy)).toBeCloseTo(4 / 3);
  });

  test('a single point or a flat figure still fits', () => {
    const flat = validateFigure({ points: { A: [5, 5], B: [9, 5] }, shapes: [{ kind: 'segment', from: 'A', to: 'B' }] }, 't')!;
    const [, y] = fitFigure(flat, { width: 400, height: 400 }, 20).toStage([5, 5]);
    expect(Number.isFinite(y)).toBe(true);
  });
});

// Live, 2026-10-19: "y = x²" placed at [0.35, 1.5] was dropped, so the
// derivative figure showed 3 of its 5 shapes.
test('a label may sit at math coordinates as well as at a named point', () => {
  const f = validateFigure(
    {
      points: { A: [1, 1] },
      shapes: [
        { kind: 'label', at: [0.35, 1.5], text: 'y = x²' },
        { kind: 'label', at: 'A', text: 'here' },
        { kind: 'label', at: 'Nowhere', text: 'dropped' },
      ],
    },
    't',
  );
  expect(f?.shapes).toEqual([
    { kind: 'label', at: [0.35, 1.5], text: 'y = x²' },
    { kind: 'label', at: 'A', text: 'here' },
  ]);
  // The spot counts toward the fit, so the label lands on the stage.
  expect(fitFigure(f!, { width: 100, height: 100 }, 0).bounds.maxY).toBe(1.5);
});
