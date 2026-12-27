import { expect, test } from 'bun:test';
import { BIGGEST, dot, type Scene } from './splashField';

const scene: Scene = { time: 3, x: 700, y: 400, gaze: 0, rings: [], near: 0 };
const size = (x: number, y: number, change: Partial<Scene> = {}) => dot(x, y, { ...scene, ...change })[2];
const sum = (x: number, change: Partial<Scene>) => {
  let all = 0;
  for (let time = 0; time < 6; time += 0.1) all += size(x, 400, { ...change, time });
  return all;
};

test('they leave his place free', () => {
  expect(size(700, 400)).toBe(0);
  expect(size(1100, 400)).toBeGreaterThan(0);
});

test('they are never still, and never touch', () => {
  expect(size(1100, 700)).not.toBe(size(1100, 700, { time: 3.5 }));
  const rings = [{ at: 0, force: 1 }, { at: 0.1, force: 1 }];
  for (let time = 0; time < 8; time += 0.07) {
    for (const x of [20, 480, 1010, 1390]) {
      const now = size(x, 500, { time, gaze: 1, rings, pointer: [x, 500], near: 1 });
      expect(now).toBeGreaterThanOrEqual(0);
      expect(now).toBeLessThanOrEqual(BIGGEST);
    }
  }
});

test('they stir on the side he looks at', () => {
  expect(sum(1050, { gaze: 1 })).toBeGreaterThan(sum(1050, { gaze: 0 }) * 1.2);
  expect(sum(1050, { gaze: -1 })).toBe(sum(1050, { gaze: 0 }));
});

test('a landing pushes them away from him', () => {
  const most = (rings: Scene['rings']) =>
    Math.max(...Array.from({ length: 60 }, (_, i) => dot(1100, 400, { ...scene, time: i / 60, rings })[0]));
  expect(most([{ at: 0, force: 1 }])).toBeGreaterThan(most([]) + 5);
});
