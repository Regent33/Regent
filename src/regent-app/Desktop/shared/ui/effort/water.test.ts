import { expect, test } from 'bun:test';
import { type Drop, foam, splash } from './water';

const hit = { x: 100, y: 12 };
/** A repeatable stand-in for Math.random. */
const dice = () => {
  let seed = 7;
  return () => (seed = (seed * 16_807) % 2_147_483_647) / 2_147_483_647;
};
const run = (power: number, seconds: number, from: readonly Drop[] = [], push = 0) => {
  const random = dice();
  let drops = from;
  for (let i = 0; i < seconds * 60; i++) drops = splash(drops, hit, power, push, 1 / 60, random);
  return drops;
};

test('more effort throws up more water, and Low none at all', () => {
  const [low, medium, high, top] = [0, 1 / 3, 2 / 3, 1].map((power) => run(power, 2).length);
  expect(low).toBe(0);
  expect(medium).toBeGreaterThan(0);
  expect(high).toBeGreaterThan(medium);
  expect(top).toBeGreaterThan(high);
});

test('pushing the thumb along splashes more, but never without end', () => {
  expect(run(0.5, 1, [], 400).length).toBeGreaterThan(run(0.5, 1).length);
  expect(run(1, 3, [], 1e6).length).toBeLessThanOrEqual(48);
});

test('part of the splash clears the thumb and lands to its right', () => {
  // The thumb is 38 px wide.
  expect(run(1, 2).some((d) => d.x > hit.x + 38)).toBe(true);
});

test('drops rise off the thumb, fall again, and are gone within a second', () => {
  const wet = run(1, 1);
  expect(wet.some((d) => d.vy < 0) && wet.some((d) => d.vy > 0)).toBe(true);
  // The room there is above the line (app/effort.css).
  expect(Math.min(...wet.map((d) => d.y))).toBeGreaterThan(hit.y - 48);
  expect(run(0, 1, wet)).toEqual([]);
});

test('the foam boils: it grows with the effort and never leaves its room', () => {
  const size = (power: number) => Math.max(...[0, 0.3, 0.7].flatMap((t) => foam(hit, power, t).map((p) => p.r)));
  expect(size(1)).toBeGreaterThan(size(1 / 3));
  for (let t = 0; t < 4; t += 0.05) {
    for (const { y, r } of foam(hit, 1, t)) {
      expect(r).toBeGreaterThanOrEqual(0);
      expect(y - r).toBeGreaterThan(hit.y - 48);
    }
  }
});
