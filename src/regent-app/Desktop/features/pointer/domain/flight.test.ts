import { describe, expect, test } from 'bun:test';
import { DWELL, fadeAfterRelease, planFlight, pointOnArc } from './flight';

describe('fadeAfterRelease', () => {
  const flight = 600;
  test('stays at least the minimum after landing, even if Butler was quick', () => {
    expect(fadeAfterRelease(500, flight)).toBe(flight + DWELL.minMs + DWELL.lingerMs - 500);
  });
  test('lingers a moment after Butler finishes speaking', () => {
    expect(fadeAfterRelease(8000, flight)).toBe(DWELL.lingerMs);
  });
  test('never outlives the cap', () => {
    expect(fadeAfterRelease(19_500, flight)).toBe(flight + DWELL.maxMs - 19_500);
    expect(fadeAfterRelease(30_000, flight)).toBe(0);
  });
});

describe('planFlight', () => {
  test('bows the arc upward and times it by distance', () => {
    const near = planFlight({ x: 100, y: 100 }, { x: 120, y: 100 });
    const far = planFlight({ x: 0, y: 800 }, { x: 2400, y: 100 });
    expect(near.durationMs).toBe(350);
    expect(far.durationMs).toBe(900);
    expect(near.control.y).toBeLessThan(100);
    expect(far.control.y).toBeLessThan(450);
  });

  test('the arc starts at the cursor and ends on the target', () => {
    const from = { x: 10, y: 400 };
    const to = { x: 600, y: 120 };
    const { control } = planFlight(from, to);
    expect(pointOnArc(from, control, to, 0)).toEqual(from);
    expect(pointOnArc(from, control, to, 1)).toEqual(to);
    const mid = pointOnArc(from, control, to, 0.5);
    expect(mid.x).toBeCloseTo(0.25 * from.x + 0.5 * control.x + 0.25 * to.x);
  });
});
