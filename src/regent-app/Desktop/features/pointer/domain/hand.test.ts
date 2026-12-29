import { describe, expect, test } from 'bun:test';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { flightMs, stretch } from './hand';

describe("Regent's own cursor", () => {
  test('arrives when the click does, however late the message was', () => {
    const act = { sent_ms: 1000, fly_ms: 180 };
    expect(flightMs(act, 1000)).toBe(180);
    expect(flightMs(act, 1050)).toBe(130);
    expect(flightMs(act, 1900)).toBe(60); // too late: still seen to move
    expect(flightMs(act, 990)).toBe(180); // a clock that stepped back
  });

  test('measures its trail', () => {
    expect(stretch({ x: 10, y: 10 }, { x: 10, y: 60 })).toEqual({ length: 50, angle: 90 });
    expect(stretch({ x: 100, y: 5 }, { x: 0, y: 5 }).angle).toBe(180);
  });

  test('the shell knows how long the deacon waits, at every speed', () => {
    const read = (path: string) => readFileSync(join(process.cwd(), path), 'utf8');
    const engine = read('../../crates/regent-tools/src/infra/computer_use/hand.rs');
    const wait = (speed: string) => Number(new RegExp(`PointerSpeed::${speed} => (\\d+)`).exec(engine)?.[1]);
    const waits = ['Normal', 'Slow', 'Fast'].map(wait);
    expect(waits).not.toContain(NaN);
    expect(read('src-tauri/src/hand.rs')).toContain(`FLIGHTS: [u64; 3] = [${waits.join(', ')}]`);
  });
});
