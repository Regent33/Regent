import { describe, expect, test } from 'bun:test';
import { companionNote, heldLongEnough, whereOnScreen } from './note';

describe('Regent anywhere: what the turn says about where you are', () => {
  test('the pointer is placed in plain words', () => {
    expect(whereOnScreen({ x: 100, y: 80 }, { width: 1500, height: 900 })).toBe('top left');
    expect(whereOnScreen({ x: 750, y: 450 }, { width: 1500, height: 900 })).toBe('middle');
    expect(whereOnScreen({ x: 1400, y: 450 }, { width: 1500, height: 900 })).toBe('right');
    expect(whereOnScreen({ x: 750, y: 880 }, { width: 1500, height: 900 })).toBe('bottom');
  });

  test('the note says "this" means the screen, and to look first, within the server cap', () => {
    const note = companionNote({ x: 100, y: 80 }, { width: 1500, height: 900 });
    expect(note).toContain('top left');
    expect(note).toContain('Use the screen result if present');
    // A fresh read is enough; a follow-up wasn't read again (2026-10-20).
    expect(note).toContain('Look with computer_use only if needed');
    const followUp = companionNote({ x: 1400, y: 880 }, { width: 1500, height: 900 }, false);
    expect(followUp).toContain('Use any earlier screen result. Look again only if they ask about it');
    expect(followUp).not.toContain('Use the screen result if present');
    expect(followUp.length).toBeLessThanOrEqual(400);
    // Live, 2026-10-18: the same question drew a triangle once and nothing the
    // next time. Drawing is the point of Regent anywhere; the note asks for it.
    expect(note).toContain('diagram block');
    expect(note).toContain('beside their pointer');
    // "Show me where..." points and circles it, pictures included, and never
    // hunts the disk (live, the same day).
    expect(note).toContain('point_at each part (mark circle) with say: your spoken answer');
    for (const message of [note, followUp]) {
      expect(message).toContain('Search workspace files only if asked');
      expect(message).not.toContain('never search files');
    }
    // Owner, 2026-10-20: Ctrl + Alt does things too, not only looks.
    expect(note).toContain('Open apps, set fields, click and type with computer_use');
    expect(note).not.toContain('Ask permission');
    const longest = companionNote({ x: 1400, y: 880 }, { width: 1500, height: 900 });
    expect(longest.length).toBeLessThanOrEqual(400); // the voice server's MAX_NOTE_CHARS
  });

  test('a tap is not a question', () => {
    const second = [new Float32Array(48_000)];
    expect(heldLongEnough(second, 48_000)).toBe(true);
    expect(heldLongEnough([new Float32Array(4_800)], 48_000)).toBe(false);
    expect(heldLongEnough([], 48_000)).toBe(false);
  });
});
