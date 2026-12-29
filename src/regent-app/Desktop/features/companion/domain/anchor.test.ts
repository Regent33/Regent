import { describe, expect, test } from 'bun:test';
import { anchorBeside, clearOf, clickArea } from './anchor';

const view = { width: 1707, height: 1067 };
const stack = { width: 460, height: 440 };

describe('anchorBeside: below-right of the pointer, where the stack fits', () => {
  test('room below and to the right: open there, past the midpoints too', () => {
    // Live test 2026-10-18: opening by "the bigger half" put the card over the
    // formula it was explaining, which sat just above-left of the pointer.
    expect(anchorBeside({ x: 1000, y: 560 }, view, stack, 18)).toEqual({ left: 1018, top: 578 });
  });

  test('no room to the right: still below, slid left until it fits', () => {
    expect(anchorBeside({ x: 1500, y: 200 }, view, stack, 18)).toEqual({ left: 1239, top: 218 });
  });

  test('no room below: still to the right, slid up until it fits', () => {
    expect(anchorBeside({ x: 300, y: 900 }, view, stack, 18)).toEqual({ left: 318, top: 619 });
  });

  test('in the corner: left of the pointer, never over it', () => {
    expect(anchorBeside({ x: 1600, y: 1000 }, view, stack, 10)).toEqual({ left: 1130, top: 619 });
  });

  test('taller than the screen: the top shows, never the reverse', () => {
    const laptop = { width: 1280, height: 720 };
    expect(anchorBeside({ x: 500, y: 360 }, laptop, { width: 440, height: 800 }, 18)).toEqual({ left: 518, top: 8 });
  });
});

describe('clearOf: out of the way of what Regent shows', () => {
  const pill = { width: 396, height: 160 };

  test('not in the way: stays where it is', () => {
    expect(clearOf({ left: 400, top: 300 }, pill, { x: 90, y: 90, width: 120, height: 40 }, view)).toEqual({ left: 400, top: 300 });
  });

  test('over a word being underlined: the shortest step that uncovers it', () => {
    // Live, 2026-12-22: the pill hid half the word it was underlining.
    const word = { x: 394, y: 363, width: 51, height: 20 };
    expect(clearOf({ left: 372, top: 274 }, pill, word, view)).toEqual({ left: 372, top: 179 });
  });

  test('no room on the short side: the next best that fits', () => {
    const word = { x: 1500, y: 500, width: 60, height: 20 };
    expect(clearOf({ left: 1303, top: 480 }, pill, word, view)).toEqual({ left: 1303, top: 544 });
  });

  test('nowhere is clear: it stays, on screen', () => {
    expect(clearOf({ left: 300, top: 300 }, pill, { x: 0, y: 0, ...view }, view)).toEqual({ left: 300, top: 300 });
  });
});

test('a card filling the screen takes every click; nothing on show takes none', () => {
  const view = { width: 1707, height: 1067 };
  const stack = { x: 418, y: 318, width: 440, height: 500 };
  expect(clickArea(stack, false, view)).toEqual(stack);
  expect(clickArea(stack, true, view)).toEqual({ x: 0, y: 0, width: 1707, height: 1067 });
  expect(clickArea(null, true, view)).toBeNull();
});
