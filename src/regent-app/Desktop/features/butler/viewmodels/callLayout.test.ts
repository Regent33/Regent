import { expect, test } from 'bun:test';
import { gridFor } from '@/shared/ui/dots/grid';
import { callLayout, OVER_BAR } from './callLayout';

const at = (w: number, h: number, who?: 'him' | 'her') => callLayout(w, h, gridFor(w, h, 1).pitch, who);

test('beside him or her, the words stay on the page and off the face, and the voice is not drawn', () => {
  const sizes = [[1690, 990], [1424, 832], [1264, 700], [924, 556]] as const;
  for (const [w, h, who] of sizes.flatMap(([w, h]) => [[w, h, 'him'], [w, h, 'her']] as const)) {
    const { beside, words, voice, mouth, middle } = at(w, h, who);
    expect(beside).toBe(true);
    expect(words.left).toBeGreaterThan(mouth[0]);
    expect(words.left + words.width).toBeLessThan(w);
    expect(words.top! + words.height).toBeLessThan(h);
    expect(voice).toBeUndefined();
    expect(middle).toBeGreaterThan((w * 5) / 12); // near the middle even in the smallest window
  }
});

test('a narrow window puts the words under him', () => {
  expect(at(760, 832, 'him').beside).toBe(false);
});

test('without him the voice has the middle, and the words fit between it and the bar', () => {
  const h = 590;
  const { words, voice } = at(920, h);
  expect(voice!.left + voice!.width / 2).toBeCloseTo(460);
  expect(voice!.top + voice!.height + words.height).toBeLessThanOrEqual(h - OVER_BAR);
});
