import { expect, test } from 'bun:test';
import { menuStep } from '@/shared/ui/menuStep';

test('the arrows go round, Home and End go to the ends', () => {
  expect(menuStep('ArrowDown', 0, 3)).toBe(1);
  expect(menuStep('ArrowDown', 2, 3)).toBe(0);
  expect(menuStep('ArrowUp', 0, 3)).toBe(2);
  expect(menuStep('Home', 2, 3)).toBe(0);
  expect(menuStep('End', 0, 3)).toBe(2);
});

test('from outside the menu, down starts at the top and up at the bottom', () => {
  expect(menuStep('ArrowDown', -1, 3)).toBe(0);
  expect(menuStep('ArrowUp', -1, 3)).toBe(2);
});

test('other keys, and a menu with nothing to pick, move nothing', () => {
  expect(menuStep('Enter', 0, 3)).toBeUndefined();
  expect(menuStep('ArrowDown', -1, 0)).toBeUndefined();
});
