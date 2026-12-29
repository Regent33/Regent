/** How many single keys turn `a` into `b`; two keys in the wrong order count as one. */
function slips(a: string, b: string): number {
  const d = Array.from({ length: a.length + 1 }, (_, i) => [i, ...Array<number>(b.length).fill(0)]);
  const at = (i: number, j: number): number => d[i]?.[j] ?? Number.POSITIVE_INFINITY;
  for (let j = 0; j <= b.length; j++) (d[0] as number[])[j] = j;
  for (let i = 1; i <= a.length; i++) {
    for (let j = 1; j <= b.length; j++) {
      const same = a[i - 1] === b[j - 1] ? 0 : 1;
      let n = Math.min(at(i - 1, j) + 1, at(i, j - 1) + 1, at(i - 1, j - 1) + same);
      if (i > 1 && j > 1 && a[i - 1] === b[j - 2] && a[i - 2] === b[j - 1]) {
        n = Math.min(n, at(i - 2, j - 2) + 1);
      }
      (d[i] as number[])[j] = n;
    }
  }
  return at(a.length, b.length);
}

/** The name somebody most likely meant, if one is close enough to say so. */
export function nearest(typed: string, names: readonly string[]): string | undefined {
  const word = typed.toLowerCase();
  const close = names
    .map((name) => ({ name, n: word.length > 2 && name.startsWith(word) ? 0 : slips(word, name) }))
    .sort((x, y) => x.n - y.n)[0];
  return close && close.n <= (word.length > 4 ? 2 : 1) ? close.name : undefined;
}
