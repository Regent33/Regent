import { describe, expect, test } from 'bun:test';
import { isPoint } from './pointer';

describe('isPoint', () => {
  test('takes a whole-pixel point with a label', () => {
    expect(isPoint({ x: -450, y: 220, label: 'Export', via: 'uia' })).toBe(true);
    const traced = { x: 1, y: 2, label: 'c', mark: 'trace', line: [10, 200, 300, 40] };
    expect(isPoint(traced)).toBe(true);
    expect(isPoint({ ...traced, line: [10, 200, 300] })).toBe(false);
    expect(isPoint({ ...traced, line: [10, 200, 300, 4.5] })).toBe(false);
    const words = { x: 1, y: 2, label: 's', mark: 'underline', lines: [[10, 20, 300, 16], [10, 44, 90, 16]] };
    expect(isPoint(words)).toBe(true);
    expect(isPoint({ ...words, lines: [[10, 20, 300]] })).toBe(false);
    expect(isPoint({ ...words, lines: 'all' })).toBe(false);
  });

  test('drops anything a model could have shaped wrong', () => {
    for (const bad of [null, 'x', {}, { x: 1.5, y: 2, label: 'a' }, { x: '1', y: 2, label: 'a' }, { x: 1, y: 2 }]) {
      expect(isPoint(bad)).toBe(false);
    }
  });
});
