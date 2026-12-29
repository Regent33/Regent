import { describe, expect, test } from 'bun:test';
import { isMark, markPath } from './mark';

const numbers = (d: string) => (d.match(/-?\d+(\.\d+)?/g) ?? []).map(Number);

describe('marks drawn around what Regent pointed at', () => {
  test('only the three marks count; anything else is the arrow', () => {
    expect(['circle', 'box', 'underline', 'trace'].every(isMark)).toBe(true);
    expect(isMark('arrow')).toBe(false);
    expect(isMark(undefined)).toBe(false);
  });

  test('a circle goes round the whole thing and the arrow lands outside it', () => {
    const { d, tip } = markPath('circle', { x: 500, y: 300, w: 200, h: 80 });
    const xs = numbers(d).filter((_, i) => i % 2 === 0);
    const ys = numbers(d).filter((_, i) => i % 2 === 1);
    expect(Math.min(...xs)).toBeLessThanOrEqual(400);
    expect(Math.max(...xs)).toBeGreaterThanOrEqual(600);
    expect(Math.min(...ys)).toBeLessThanOrEqual(260);
    expect(Math.max(...ys)).toBeGreaterThanOrEqual(340);
    // Off the thing itself: past its right or bottom edge.
    expect(tip.x > 600 || tip.y > 340).toBe(true);
  });

  test('a box and an underline sit outside the thing', () => {
    const box = markPath('box', { x: 100, y: 100, w: 40, h: 20 });
    expect(box.d.startsWith('M70 80H130V120H70')).toBe(true);
    expect(box.tip).toEqual({ x: 130, y: 120 });
    const line = markPath('underline', { x: 100, y: 100, w: 40, h: 20 });
    expect(numbers(line.d)[1]).toBe(115); // just under the bottom edge
  });

  test('a sentence over two lines is underlined on both, without striking the next one', () => {
    const lines = [[300, 100, 400, 16], [80, 124, 150, 16]];
    const { d, tip } = markPath('underline', { x: 390, y: 120, w: 620, h: 40, lines });
    const [first, second] = d.split('M').slice(1).map(numbers);
    expect([first[0], first[1], first[4]]).toEqual([297, 121, 703]);
    expect([second[0], second[1], second[4]]).toEqual([77, 145, 233]);
    expect(first[1]).toBeLessThan(124); // above the second line's letters
    expect(tip.x).toBeGreaterThan(230); // past the last word
  });

  test('a point with no size still gets a visible mark', () => {
    const xs = numbers(markPath('circle', { x: 50, y: 50, w: 0, h: 0 }).d).filter((_, i) => i % 2 === 0);
    expect(Math.max(...xs) - Math.min(...xs)).toBeGreaterThan(80);
  });

  test('a line is traced end to end, and the arrow lands past its end', () => {
    // Live 2026-10-18: a slanted hypotenuse got a flat underline below it.
    const { d, tip } = markPath('trace', { x: 0, y: 0, w: 0, h: 0, line: [100, 400, 400, 100] });
    const [sx, sy] = numbers(d);
    expect(sx).toBeLessThan(100);
    expect(sy).toBeGreaterThan(400);
    expect(tip.x).toBeGreaterThan(400);
    expect(tip.y).toBeLessThan(100);
    // No line: a trace falls back to the circle.
    expect(markPath('trace', { x: 50, y: 50, w: 20, h: 20 }).d).toBe(markPath('circle', { x: 50, y: 50, w: 20, h: 20 }).d);
  });
});
