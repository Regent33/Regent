// Roving tabindex for a menu: exactly one item is a Tab stop (the one last
// focused, else the preferred one, else the first); arrow keys reach the rest.
export function tabStop(
  items: readonly string[],
  ...preferred: readonly (string | undefined)[]
): string | undefined {
  return preferred.find((p) => p !== undefined && items.includes(p)) ?? items[0];
}
