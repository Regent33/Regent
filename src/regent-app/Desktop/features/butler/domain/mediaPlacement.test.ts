import { expect, test } from 'bun:test';
import { BAR_HEIGHT, frameRatio, placeMedia } from './mediaPlacement';

const screens = [
  { width: 1280, height: 800 },
  { width: 1920, height: 1080 },
  { width: 1024, height: 700 },
  { width: 1000, height: 620 },
];
const ratios = [16 / 9, 4 / 3, 1, 0.62, 2.4];

test('the card never covers the captions, the call buttons or the top bar', () => {
  for (const view of screens)
    for (const ratio of ratios)
      for (const centred of [true, false]) {
        const { x, y, width, ratio: shape } = placeMedia(view, ratio, centred);
        const bottom = y + width / shape + BAR_HEIGHT;
        expect(y).toBeGreaterThanOrEqual(56);
        expect(bottom).toBeLessThanOrEqual(view.height - 220);
        expect(x).toBeGreaterThanOrEqual(24);
        expect(x + width).toBeLessThanOrEqual(view.width - 24);
      }
});

test('in the middle while it is the answer, at the right edge beside a map or diagram', () => {
  const view = { width: 1280, height: 800 };
  const middle = placeMedia(view, 16 / 9, true);
  expect(middle.x + middle.width / 2).toBeCloseTo(640, 0);
  const side = placeMedia(view, 16 / 9, false);
  expect(side.x + side.width).toBe(1256);
  expect(side.width).toBeLessThan(middle.width);
  expect(side.x).toBeGreaterThan(640 + 100); // the subject in the middle stays clear
});

test('an open panel keeps its place: the card moves over instead of covering it', () => {
  const view = { width: 1280, height: 800 };
  expect(placeMedia(view, 16 / 9, true, 324).x).toBeGreaterThanOrEqual(324 + 24);
  // No room for both on a small window: the card takes the middle.
  expect(placeMedia({ width: 720, height: 700 }, 16 / 9, true, 520).x).toBeLessThan(520);
});

test('beside his words it stays over them, smaller when it must', () => {
  const view = { width: 1420, height: 820 };
  const floor = 354;
  for (const ratio of [16 / 9, 1.5, 1.35]) {
    const { y, width } = placeMedia(view, ratio, false, 0, floor);
    expect(y + width / ratio + BAR_HEIGHT).toBeLessThan(floor);
  }
  expect(placeMedia(view, 16 / 9, false, 0, floor).width).toBeGreaterThan(300);
});

test('a banner or a phone screenshot gets a frame of a sane shape', () => {
  expect(frameRatio(9)).toBe(2.4);
  expect(frameRatio(0.2)).toBe(0.62);
  expect(frameRatio(1.5)).toBe(1.5);
});
