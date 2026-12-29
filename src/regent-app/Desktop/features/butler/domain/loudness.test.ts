import { expect, test } from 'bun:test';
import { canBeThem, voiceLevel } from './loudness';

const tone = (loud: number, length = 2048) => Float32Array.from({ length }, (_, i) => loud * Math.sin((i * Math.PI) / 120));

test('a voice is as loud as its words, not as its pauses', () => {
  const words = [tone(0.3), new Float32Array(2048), tone(0.3), new Float32Array(2048)];
  expect(voiceLevel(words, 0.006)).toBeCloseTo(0.3 / Math.SQRT2, 2);
  // One long piece is the same as many short ones.
  expect(voiceLevel([tone(0.3, 2048 * 9)], 0.006)).toBeCloseTo(0.3 / Math.SQRT2, 2);
  expect(voiceLevel([new Float32Array(4096)], 0.006)).toBe(0);
});

test('softly spoken is still them, across the room is not', () => {
  expect(canBeThem(0.1, 0.2)).toBe(true);
  expect(canBeThem(0.07, 0.2)).toBe(false);
  expect(canBeThem(0.01, 0)).toBe(true);
});
