import { expect, test } from 'bun:test';
import { drawsGlass } from './glass';

test('only Windows 11 from its 2022 update on draws the glass', () => {
  expect(drawsGlass('Windows', '19.0.0')).toBe(true);
  expect(drawsGlass('Windows', '15.0.0')).toBe(true);
  expect(drawsGlass('Windows', '14.0.0')).toBe(false); // the first Windows 11
  expect(drawsGlass('Windows', '10.0.0')).toBe(false); // Windows 10
  expect(drawsGlass('macOS', '26.0.0')).toBe(false);
  expect(drawsGlass('Linux', '')).toBe(false);
  expect(drawsGlass()).toBe(false);
});
