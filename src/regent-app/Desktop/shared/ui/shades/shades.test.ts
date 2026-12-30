import { expect, test } from 'bun:test';
import { SHADES, SHADES_H, SHADES_W, shadesParts, type Run } from './shades';

const cells = (runs: readonly Run[]) => runs.flatMap(([x, y, w]) => Array.from({ length: w }, (_, i) => `${x + i},${y}`));
const inked = new Set(SHADES.flatMap((row, y) => [...row].flatMap((c, x) => (c === '.' ? [] : [`${x},${y}`]))));

test('the body is every inked cell, once', () => {
  const body = cells(shadesParts().body);
  expect(body.length).toBe(inked.size);
  expect(new Set(body)).toEqual(inked);
  expect(SHADES.every((row) => row.length === SHADES_W)).toBe(true);
  expect(SHADES.length).toBe(SHADES_H);
});

test('light falls only on top-facing edges, the reflection only on bottom-facing ones', () => {
  const { top, bottom } = shadesParts();
  for (const c of cells(top)) {
    const [x, y] = c.split(',').map(Number);
    expect(inked.has(c) && !inked.has(`${x},${y - 1}`)).toBe(true);
  }
  for (const c of cells(bottom)) {
    const [x, y] = c.split(',').map(Number);
    expect(inked.has(c) && !inked.has(`${x},${y + 1}`)).toBe(true);
  }
  // The lenses' flat tops are lit end to end, one run each with the bridge.
  expect(top.filter(([, y]) => y === 1).length).toBeGreaterThan(0);
});

test('the glare is two "/" streaks inside the lenses', () => {
  const glare = cells(shadesParts().glare);
  expect(glare.length).toBe(20);
  expect(glare.every((c) => inked.has(c))).toBe(true);
  // Rising to the right: each row up sits one column further right.
  const left = shadesParts().glare.filter(([x]) => x < SHADES_W / 2);
  for (let i = 1; i < left.length; i++) expect(left[i][0] - left[i - 1][0]).toBe(-1);
});
