import { describe, expect, test } from 'bun:test';
import { createBlackWatch, isBlackFrame } from './frameCheck';

const W = 64 * 48;

/** A frame whose mean/stddev are close to the given values: a few bright
 * pixels on black (what a nearly-black camera with noise looks like). */
function frameWith(mean: number, std: number): Uint8Array {
  const v = Math.round((std * std + mean * mean) / mean);
  const n = Math.round((mean * W) / v);
  const f = new Uint8Array(W);
  f.fill(v, 0, n);
  return f;
}

describe('isBlackFrame', () => {
  test('an all-1 frame is black', () => {
    expect(isBlackFrame(new Uint8Array(W).fill(1))).toBe(true);
  });

  test("this morning's real frame (mean 1.7, stddev 11.2) is black", () => {
    expect(isBlackFrame(frameWith(1.7, 11.2))).toBe(true);
  });

  test('a mid-grey gradient is not black', () => {
    const grad = Uint8Array.from({ length: W }, (_, i) => 60 + (i % 64) * 2);
    expect(isBlackFrame(grad)).toBe(false);
  });

  test('a dark but busy room (high stddev) is not black', () => {
    const f = Uint8Array.from({ length: W }, (_, i) => (i % 2 === 0 ? 0 : 60));
    expect(isBlackFrame(f)).toBe(false);
  });

  test('a bright flat wall is not black', () => {
    expect(isBlackFrame(new Uint8Array(W).fill(180))).toBe(false);
  });

  test('an empty sample is not called black', () => {
    expect(isBlackFrame(new Uint8Array(0))).toBe(false);
  });
});

describe('createBlackWatch', () => {
  test('three black frames in a row flip to black; none of them post', () => {
    const states: string[] = [];
    const watch = createBlackWatch((s) => states.push(s));
    expect(watch.accept(true)).toBe(false);
    expect(watch.accept(true)).toBe(false);
    expect(states).toEqual([]);
    expect(watch.accept(true)).toBe(false);
    expect(states).toEqual(['black']);
    expect(watch.accept(true)).toBe(false);
    expect(states).toEqual(['black']); // said once
  });

  test('a normal frame recovers to on and posting resumes', () => {
    const states: string[] = [];
    const watch = createBlackWatch((s) => states.push(s));
    for (let i = 0; i < 3; i++) watch.accept(true);
    expect(watch.accept(false)).toBe(true);
    expect(states).toEqual(['black', 'on']);
    expect(watch.accept(false)).toBe(true);
    expect(states).toEqual(['black', 'on']);
  });

  test('a lone black frame between good ones never trips it', () => {
    const states: string[] = [];
    const watch = createBlackWatch((s) => states.push(s));
    watch.accept(true);
    watch.accept(true);
    expect(watch.accept(false)).toBe(true);
    watch.accept(true);
    watch.accept(true);
    expect(states).toEqual([]);
  });
});

describe('a camera that stops sending pictures', () => {
  test('three failed grabs in a row report black, with the no-picture cause', () => {
    const states: Array<[string, string | undefined]> = [];
    const watch = createBlackWatch((s, cause) => states.push([s, cause]));
    watch.fail();
    watch.fail();
    expect(states).toEqual([]);
    watch.fail();
    watch.fail();
    expect(states).toEqual([['black', 'nopicture']]); // said once
  });

  test('a good frame in between resets the count, and ends the state', () => {
    const states: string[] = [];
    const watch = createBlackWatch((s) => states.push(s));
    watch.fail();
    watch.fail();
    expect(watch.accept(false)).toBe(true);
    watch.fail();
    watch.fail();
    expect(states).toEqual([]);
    watch.fail();
    expect(states).toEqual(['black']);
    expect(watch.accept(false)).toBe(true);
    expect(states).toEqual(['black', 'on']);
  });
});
