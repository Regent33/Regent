// The computer science behind the drawings: worked out here, so a diagram shows
// what an algorithm really does and not what a model remembers of it.

export type Gate = 'AND' | 'OR' | 'XOR' | 'NAND' | 'NOR' | 'NOT';
export type Logic = { name: string } | { gate: Gate; of: Logic[] };

const WORDS: Record<string, Gate> = {
  and: 'AND', '&': 'AND', '&&': 'AND', '∧': 'AND', '·': 'AND', '*': 'AND', or: 'OR', '|': 'OR', '||': 'OR', '∨': 'OR', '+': 'OR', xor: 'XOR', '^': 'XOR', '⊕': 'XOR',
  nand: 'NAND', nor: 'NOR', not: 'NOT', '!': 'NOT', '¬': 'NOT', '~': 'NOT',
};
/** Which binds first: AND before XOR before OR. */
const ORDER: readonly (readonly Gate[])[] = [['OR', 'NOR'], ['XOR'], ['AND', 'NAND']];

/** "(A AND B) OR NOT C"; `undefined` when it can't be read. */
export function readLogic(text: string): Logic | undefined {
  const parts = text.replace(/^\s*\w+\s*=/, '').match(/&&|\|\||[A-Za-z]\w*|[()&|∧∨·*+^⊕!¬~]/g) ?? [];
  if (parts.length === 0 || parts.length > 40) return undefined;
  let i = 0;
  const gate = () => WORDS[(parts[i] ?? '').toLowerCase()];
  const level = (k: number): Logic | undefined => {
    if (k === ORDER.length) return one();
    let a = level(k + 1);
    for (let g = gate(); a !== undefined && g !== undefined && ORDER[k].includes(g); g = gate()) {
      i++;
      const b = level(k + 1);
      if (b === undefined) return undefined;
      // A AND B AND C is one gate with three ways in.
      a = 'gate' in a && a.gate === g && (g === 'AND' || g === 'OR') && parts[i - 1] !== ')' && a.of.length < 4 && !closed.has(a) ? { gate: g, of: [...a.of, b] } : { gate: g, of: [a, b] };
    }
    return a;
  };
  const closed = new Set<Logic>();
  const one = (): Logic | undefined => {
    if (gate() === 'NOT') { i++; const a = one(); return a && { gate: 'NOT', of: [a] }; }
    const p = parts[i++];
    if (p === '(') { const a = level(0); if (a === undefined || parts[i++] !== ')') return undefined; closed.add(a); return a; }
    return p !== undefined && /^[A-Za-z]/.test(p) && WORDS[p.toLowerCase()] === undefined ? { name: p } : undefined;
  };
  const all = level(0);
  return i === parts.length ? all : undefined;
}
export function decide(l: Logic, on: (name: string) => boolean): boolean {
  if ('name' in l) return on(l.name);
  const v = l.of.map((x) => decide(x, on));
  switch (l.gate) {
    case 'AND': return v.every(Boolean);
    case 'NAND': return !v.every(Boolean);
    case 'OR': return v.some(Boolean);
    case 'NOR': return !v.some(Boolean);
    case 'XOR': return v.filter(Boolean).length % 2 === 1;
    default: return !v[0];
  }
}
export const namesIn = (l: Logic): string[] => ('name' in l ? [l.name] : [...new Set(l.of.flatMap(namesIn))]);
/** The gates on the longest way through. */
export const depthOf = (l: Logic): number => ('name' in l ? 0 : 1 + Math.max(...l.of.map(depthOf)));

export interface Leaf { value: number; left?: Leaf; right?: Leaf }
/** Values put into a search tree one after the other; a value twice is there once. */
export function searchTree(values: readonly number[]): Leaf | undefined {
  let root: Leaf | undefined;
  for (const value of values) {
    if (root === undefined) { root = { value }; continue; }
    for (let at = root; at.value !== value; ) {
      const side: 'left' | 'right' = value < at.value ? 'left' : 'right';
      const next: Leaf = (at[side] ??= { value });
      at = next;
    }
  }
  return root;
}
/** Every value that is looked at on the way to one. */
export function lookFor(root: Leaf | undefined, value: number): number[] {
  const seen: number[] = [];
  for (let at = root; at !== undefined; at = value < at.value ? at.left : at.right) { seen.push(at.value); if (at.value === value) break; }
  return seen;
}

/** Each step of halving a sorted list: what is left, and the middle that is looked at. */
export function halving(sorted: readonly number[], value: number): { from: number; to: number; mid: number }[] {
  const steps = [];
  let [from, to] = [0, sorted.length - 1];
  while (from <= to) {
    const mid = Math.floor((from + to) / 2);
    steps.push({ from, to, mid });
    if (sorted[mid] === value) break;
    if (sorted[mid] < value) from = mid + 1;
    else to = mid - 1;
  }
  return steps;
}

export interface Way { from: string; to: string; cost: number }
/** The cheapest way through a net, by Dijkstra; ways go in both directions. */
export function cheapest(ways: readonly Way[], start: string, end: string): { path: string[]; cost: number } | undefined {
  const cost = new Map([[start, 0]]);
  const via = new Map<string, string>();
  const done = new Set<string>();
  for (;;) {
    let at: string | undefined;
    for (const [n, c] of cost) if (!done.has(n) && (at === undefined || c < cost.get(at)!)) at = n;
    if (at === undefined) return undefined;
    if (at === end) break;
    done.add(at);
    for (const w of ways) {
      const to = w.from === at ? w.to : w.to === at ? w.from : undefined;
      const sum = cost.get(at)! + Math.max(0, w.cost);
      if (to !== undefined && !done.has(to) && sum < (cost.get(to) ?? Infinity)) { cost.set(to, sum); via.set(to, at); }
    }
  }
  const path = [end];
  while (path[0] !== start) path.unshift(via.get(path[0])!);
  return { path, cost: cost.get(end)! };
}

export interface Call { n: number; gives: number; calls: Call[] }
/** A function that calls itself with a little less, until `stop`. */
export function calls(n: number, less: readonly number[], stop: number, join: 'add' | 'multiply'): Call {
  if (n <= stop) return { n, gives: join === 'multiply' ? 1 : Math.max(n, 0), calls: [] };
  const kids = less.map((by) => calls(n - Math.max(1, by), less, stop, join));
  const all = kids.map((k) => k.gives);
  return { n, gives: join === 'multiply' ? n * all.reduce((a, b) => a * b, 1) : all.reduce((a, b) => a + b, 0), calls: kids };
}

/** The place of a word in a table of so many: its letters added up, and what is left over. */
export const placeOf = (word: string, places: number): number => [...word].reduce((a, c) => a + c.codePointAt(0)!, 0) % places;
