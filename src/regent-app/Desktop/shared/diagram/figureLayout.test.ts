import { describe, expect, test } from 'bun:test';
import { angleArc, labelSpot, niceStep, rightAngleMark } from './figureLayout';

describe('figure layout (stage pixels, y down)', () => {
  test("a side's label sits off its middle, away from the shape", () => {
    const [x, y] = labelSpot([0, 0], [100, 0], [50, 50], 18);
    expect(x).toBeCloseTo(50);
    expect(y).toBeCloseTo(-18);
  });

  test('beside an upright side, the label clears its own width', () => {
    const [x] = labelSpot([0, 0], [0, 100], [50, 50], 18, 24);
    expect(x).toBeCloseTo(-42, 0); // gap + half the label's width, to the left
  });

  test('the right-angle mark is a square along both sides', () => {
    expect(rightAngleMark([0, 0], [100, 0], [0, -100], 10)).toEqual([
      [10, 0],
      [10, -10],
      [0, -10],
    ]);
  });

  test("an angle's arc runs between its sides, label on the bisector", () => {
    const { path, label } = angleArc([0, 0], [100, 0], [0, -100], 20);
    expect(path).toBe('M 20 0 A 20 20 0 0 0 0 -20');
    expect(label[0]).toBeCloseTo(34 * Math.SQRT1_2);
    expect(label[1]).toBeCloseTo(-34 * Math.SQRT1_2);
  });

  test('axis ticks land on round numbers', () => {
    expect(niceStep(10)).toBe(2);
    expect(niceStep(0.5)).toBeCloseTo(0.1);
    expect(niceStep(300)).toBe(50);
  });
});
