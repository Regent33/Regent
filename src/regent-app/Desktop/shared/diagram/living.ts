// The sums of life, small enough to do while it is drawn: the genetic code,
// what children inherit, who eats whom, and how many there will be.

/** The standard code, first, second and third letter each in the order U C A G. */
const CODE = 'FFLLSSSSYY**CC*WLLLLPPPPHHQQRRRRIIIMTTTTNNKKSSRRVVVVAAAADDEEGGGG';
export const AMINO: Record<string, readonly [string, string]> = {
  A: ['Ala', 'alanine'], R: ['Arg', 'arginine'], N: ['Asn', 'asparagine'], D: ['Asp', 'aspartate'], C: ['Cys', 'cysteine'], Q: ['Gln', 'glutamine'], E: ['Glu', 'glutamate'], G: ['Gly', 'glycine'], H: ['His', 'histidine'], I: ['Ile', 'isoleucine'],
  L: ['Leu', 'leucine'], K: ['Lys', 'lysine'], M: ['Met', 'methionine'], F: ['Phe', 'phenylalanine'], P: ['Pro', 'proline'], S: ['Ser', 'serine'], T: ['Thr', 'threonine'], W: ['Trp', 'tryptophan'], Y: ['Tyr', 'tyrosine'], V: ['Val', 'valine'], '*': ['Stop', 'stop'],
};
/** Only the letters of DNA or RNA, as RNA. */
export const asRna = (s: string): string => s.toUpperCase().replace(/[^ACGTU]/g, '').replace(/T/g, 'U');
export const asDna = (s: string): string => asRna(s).replace(/U/g, 'T');
const PAIR: Record<string, string> = { A: 'T', T: 'A', G: 'C', C: 'G' };
/** The other strand of DNA, letter under letter. */
export const partner = (dna: string): string => [...asDna(dna)].map((c) => PAIR[c]).join('');
export const amino = (codon: string): string => { const [a, b, c] = [...asRna(codon)].map((l) => 'UCAG'.indexOf(l)); return CODE[a * 16 + b * 4 + c] ?? ''; };
export const codons = (rna: string): string[] => asRna(rna).match(/.{3}/g) ?? [];

interface Change { kind: 'none' | 'silent' | 'missense' | 'nonsense' | 'shift' | 'insert' | 'delete'; /** The first letter that differs. */ at: number; /** Letters more (or less) than before. */ more: number; codon: number }
/** What a change in the letters does to the protein. */
export function change(before: string, after: string): Change {
  const [a, b] = [asRna(before), asRna(after)];
  const more = b.length - a.length;
  let at = 0;
  while (at < Math.min(a.length, b.length) && a[at] === b[at]) at++;
  const codon = Math.floor(at / 3);
  if (at === a.length && more === 0) return { kind: 'none', at: -1, more, codon: -1 };
  if (more % 3 !== 0) return { kind: 'shift', at, more, codon };
  if (more !== 0) return { kind: more > 0 ? 'insert' : 'delete', at, more, codon };
  const [x, y] = [codons(a).map(amino), codons(b).map(amino)];
  const differs = x.findIndex((v, i) => v !== y[i]);
  if (differs < 0) return { kind: 'silent', at, more, codon };
  return { kind: y[differs] === '*' ? 'nonsense' : 'missense', at, more, codon: differs };
}

/** The kinds of egg or sperm someone with these two pairs of genes can make. */
function gametes(genes: string): string[] {
  const [a, b, c, d] = genes;
  return [a + c, a + d, b + c, b + d];
}
/** A pair with the strong letter first. */
const pairOf = (x: string, y: string) => (x < y ? x + y : y + x);
interface Child { genes: string; strong: readonly [boolean, boolean] }
export function cross(one: string, two: string): { top: string[]; side: string[]; cells: Child[][]; counts: number[] } {
  const [side, top] = [gametes(one), gametes(two)];
  const cells = side.map((g) => top.map((h): Child => { const genes = pairOf(g[0], h[0]) + pairOf(g[1], h[1]); return { genes, strong: [/[A-Z]/.test(genes.slice(0, 2)), /[A-Z]/.test(genes.slice(2))] }; }));
  const all = cells.flat();
  const count = (p: boolean, q: boolean) => all.filter((c) => c.strong[0] === p && c.strong[1] === q).length;
  return { top, side, cells, counts: [count(true, true), count(true, false), count(false, true), count(false, false)] };
}

/** How high each stands: what eats nothing is 1, all others one more than the mean of what they eat. */
export function foodLevels(names: readonly string[], eats: readonly { eater: string; food: string }[]): Map<string, number> {
  let level = new Map(names.map((n) => [n, 1]));
  // Goes round until it settles; rings of eaters are cut off after enough rounds.
  for (let round = 0; round < 60; round++) {
    level = new Map(names.map((n) => {
      const foods = eats.filter((e) => e.eater === n && e.food !== n);
      return [n, foods.length === 0 ? 1 : Math.min(8, 1 + foods.reduce((a, e) => a + (level.get(e.food) ?? 1), 0) / foods.length)] as const;
    }));
  }
  return level;
}

/** Small steps of a system that changes by itself, each halved by a look ahead (midpoint). */
function run<T extends readonly number[]>(start: T, slope: (v: T) => number[], time: number, steps: number): T[] {
  const out = [start];
  const inner = 12;
  const dt = time / steps / inner;
  for (let i = 0; i < steps; i++) {
    let v = out[out.length - 1];
    for (let j = 0; j < inner; j++) {
      const half = slope(v).map((d, k) => v[k] + (d * dt) / 2) as unknown as T;
      v = slope(half).map((d, k) => Math.max(0, v[k] + d * dt)) as unknown as T;
    }
    out.push(v);
  }
  return out;
}
/** Hunters and hunted (Lotka and Volterra): born, eaten, born from eating, died. */
export const hunt = (prey: number, hunters: number, { birth, eaten, gain, death }: { birth: number; eaten: number; gain: number; death: number }, time: number, steps = 240) =>
  run([prey, hunters] as const, ([x, y]) => [birth * x - eaten * x * y, gain * x * y - death * y], time, steps);
/** An illness in a crowd: who can still catch it, who has it, who is over it; in shares of 1. */
export const spread = (first: number, perSick: number, days: number, time: number, steps = 240) =>
  run([1 - first, first, 0] as const, ([s, i]) => [(-perSick / days) * s * i, (perSick / days) * s * i - i / days, i / days], time, steps);
/** Growth that slows down as the place fills up. */
export const filling = (start: number, rate: number, limit: number, t: number): number => limit / (1 + ((limit - start) / start) * Math.exp(-rate * t));
/** The share of an inherited trait after each round, when its bearers have `better` times as many young. */
export function chosen(share: number, better: number, rounds: number): number[] {
  const out = [share];
  for (let i = 0; i < rounds; i++) { const p = out[out.length - 1]; out.push((p * better) / (p * better + 1 - p)); }
  return out;
}
