import { describe, expect, test } from 'bun:test';
import { growth, typeOut } from './typeOut';

describe('typeOut: when each word appears', () => {
  test('words follow each other without a gap, longer ones taking longer', () => {
    expect(typeOut(['A', 'plane', 'lands.'], [], 1_000)).toEqual([
      { at: 1_000, ms: 52 },
      { at: 1_052, ms: 156 },
      { at: 1_208, ms: 182 },
    ]);
  });

  test('a new sentence waits for the one still typing, and what is typed never moves', () => {
    const first = typeOut(['One.'], [], 0); // done at 130
    const both = typeOut(['One.', 'Two.'], first, 40);
    expect(both[0]).toBe(first[0]);
    expect(both[1].at).toBe(130);
    expect(typeOut(['One.', 'Two.'], both, 900)).toBe(both);
    expect(typeOut(['One.', 'Two.'], first, 900)[1].at).toBe(900);
  });

  test('a long answer that arrives whole is typed within two seconds', () => {
    const words = 'A long answer that came without any voice at all. '.repeat(12).trim().split(' ');
    const last = typeOut(words, [], 0).at(-1);
    expect((last?.at ?? 0) + (last?.ms ?? 0)).toBeLessThan(2_000);
  });
});

describe('growth: the bubble hugs what is typed', () => {
  const typed = [0, 1, 2, 3].map((i) => ({ at: i * 200, ms: 200 }));

  test('it widens with the caret and never narrows for a shorter line', () => {
    const { widths } = growth(
      [
        { right: 50, bottom: 19 },
        { right: 120, bottom: 19 },
        { right: 40, bottom: 38 },
      ],
      typed,
      76,
    );
    expect(widths.map((w) => w.width)).toEqual([0, 50, 50, 120, 120, 120]);
  });

  test('the next line is open by its first letter, not after', () => {
    const { heights } = growth([{ right: 50, bottom: 19 }, { right: 50, bottom: 38 }], typed, 76);
    expect(heights.slice(2)).toEqual([
      { at: 100, height: 19, y: 0 },
      { at: 200, height: 38, y: 0 },
    ]);
  });

  // The sentence arrives at 900: a line that opened before then would be late.
  test('after a pause, the line opens with the word', () => {
    const { heights } = growth([{ right: 50, bottom: 19 }, { right: 50, bottom: 38 }], [typed[0], { at: 900, ms: 200 }], 76);
    expect(heights.slice(2)).toEqual([
      { at: 900, height: 19, y: 0 },
      { at: 1_000, height: 38, y: 0 },
    ]);
  });

  test('past the last line it holds, the oldest line leaves', () => {
    const { heights } = growth([19, 38, 57].map((bottom) => ({ right: 50, bottom })), typed, 38);
    expect(heights.at(-1)).toMatchObject({ height: 38, y: 19 });
  });

  // The browser refuses an animation whose steps go back in time.
  test('time never runs backwards, even with a word on every line', () => {
    const { widths, heights } = growth([19, 38, 57, 76].map((bottom) => ({ right: 50, bottom })), typed, 57);
    for (const track of [widths, heights]) {
      const times = track.map((step) => step.at);
      expect(times).toEqual([...times].sort((a, b) => a - b));
    }
  });
});
