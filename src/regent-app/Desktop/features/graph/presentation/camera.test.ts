// The graph's camera and its names (Section 7, zero I/O): the screen↔world
// round trip, zoom toward the pointer, framing inside the free part of the
// view, and which names fit.
import { describe, expect, test } from 'bun:test';
import { fitToContent, screenToWorld, worldToScreen, zoomAt } from './camera';
import { LabelGrid, wrapName } from './labels';

describe('camera', () => {
  test('screen↔world is a round-trip under an offset camera', () => {
    const cam = { x: 120, y: -40, k: 2.5 };
    const w = screenToWorld(cam, 300, 200);
    const back = worldToScreen(cam, w.x, w.y);
    expect(back.x).toBeCloseTo(300, 6);
    expect(back.y).toBeCloseTo(200, 6);
  });

  test('zoomAt pins the world point under the cursor', () => {
    const cam = { x: 50, y: 30, k: 1 };
    const before = screenToWorld(cam, 400, 260);
    const next = zoomAt(cam, 400, 260, 1.4);
    const after = worldToScreen(next, before.x, before.y);
    expect(after.x).toBeCloseTo(400, 6);
    expect(after.y).toBeCloseTo(260, 6);
    expect(next.k).toBeCloseTo(1.4, 6);
  });

  test('zoom is clamped to the allowed range', () => {
    expect(zoomAt({ x: 0, y: 0, k: 4 }, 0, 0, 100).k).toBe(5);
    expect(zoomAt({ x: 0, y: 0, k: 0.1 }, 0, 0, 0.001).k).toBe(0.08);
  });

  test('fitToContent keeps every memory inside the room the panels leave', () => {
    const points = [
      { x: -300, y: -80 },
      { x: 500, y: 240 },
    ];
    const inset = { top: 80, right: 400, bottom: 30, left: 120 };
    const cam = fitToContent(points, 1000, 700, inset, 1.5);
    for (const p of points) {
      const s = worldToScreen(cam, p.x, p.y);
      expect(s.x).toBeGreaterThanOrEqual(120);
      expect(s.x).toBeLessThanOrEqual(600);
      expect(s.y).toBeGreaterThanOrEqual(80);
      expect(s.y).toBeLessThanOrEqual(670);
    }
  });

  test('a single memory sits in the middle, no closer than asked', () => {
    const cam = fitToContent([{ x: 10, y: 20 }], 800, 600, { top: 0, right: 0, bottom: 0, left: 0 }, 1.5);
    expect(cam.k).toBe(1.5);
    expect(worldToScreen(cam, 10, 20)).toEqual({ x: 400, y: 300 });
  });
});

describe('names', () => {
  const measure = (text: string) => text.length; // one unit a letter
  test('wrap on words and end in … when there is more', () => {
    expect(wrapName('Kofi Ansong', 20, 2, measure)).toEqual(['Kofi Ansong']);
    expect(wrapName('Teo prefers short written updates', 12, 2, measure)).toEqual(['Teo prefers', 'short…']);
    expect(wrapName('Donaudampfschiff', 6, 2, measure)).toEqual(['Donau…']);
    expect(wrapName('', 6, 2, measure)).toEqual([]);
  });

  test('a name is turned away by another name, not by its own dot', () => {
    const grid = new LabelGrid(400, 200);
    grid.fill(0, 100, 100, 20, 20);
    expect(grid.claim(0, 60, 118, 100, 15)).toBe(true);
    expect(grid.claim(1, 140, 118, 100, 15)).toBe(false);
    expect(grid.claim(1, 140, 150, 100, 15)).toBe(true);
  });
});
