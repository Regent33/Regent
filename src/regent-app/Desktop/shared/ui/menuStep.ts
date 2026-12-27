// Which item of a menu the focus goes to on a key press: the arrows go round,
// Home and End go to the ends. `at` is -1 while the focus is outside the menu.
// Undefined: not a key that moves.
export function menuStep(key: string, at: number, count: number): number | undefined {
  if (count === 0) return undefined;
  if (key === 'ArrowDown') return (at + 1) % count;
  if (key === 'ArrowUp') return (Math.max(at, 0) - 1 + count) % count;
  if (key === 'Home') return 0;
  if (key === 'End') return count - 1;
  return undefined;
}
