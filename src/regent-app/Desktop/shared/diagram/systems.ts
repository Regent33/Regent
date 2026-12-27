// How computers share, remember, lock and link, worked out for the drawings in
// print/systems.ts.

export interface Job { name: string; time: number; from: number }
export interface Run { job: number; from: number; to: number }
/** Who has the processor when: in turns, in the order they came, or the shortest first. */
export function share(jobs: readonly Job[], rule: 'turns' | 'first' | 'shortest', slice: number): { runs: Run[]; waited: number[] } {
  const left = jobs.map((j) => j.time);
  const runs: Run[] = [];
  const done = jobs.map(() => 0);
  const line: number[] = [];
  const come = (after: number, until: number) => jobs.forEach((j, i) => { if (j.from > after && j.from <= until) line.push(i); });
  let now = Math.min(...jobs.map((j) => j.from));
  come(-Infinity, now);
  while (left.some((l) => l > 0) && runs.length < 200) {
    if (line.length === 0) { const next = Math.min(...jobs.filter((_, i) => left[i] > 0).map((j) => j.from)); come(now, next); now = next; continue; }
    if (rule === 'shortest') line.sort((a, b) => left[a] - left[b] || a - b);
    const job = line.shift()!;
    const long = rule === 'turns' ? Math.min(slice, left[job]) : left[job];
    const last = runs[runs.length - 1];
    if (last?.job === job && last.to === now) last.to = now + long;
    else runs.push({ job, from: now, to: now + long });
    left[job] -= long;
    // Whoever came meanwhile stands before the one who has to go on later.
    come(now, now + long);
    now += long;
    if (left[job] > 1e-9) line.push(job);
    else done[job] = now;
  }
  return { runs, waited: jobs.map((j, i) => done[i] - j.from - j.time) };
}

/** What a small memory holds after each question; the first one is the next to go. */
export function remember(asks: readonly string[], places: number, rule: 'used' | 'came'): { held: string[]; hit: boolean }[] {
  let held: string[] = [];
  return asks.map((a) => {
    const hit = held.includes(a);
    if (hit) { if (rule === 'used') held = [...held.filter((x) => x !== a), a]; }
    else held = [...held, a].slice(-places);
    return { held: [...held], hit };
  });
}

export interface Letter { letter: string; ends: boolean; next: Letter[] }
/** Words that share their beginnings. */
export function wordTree(words: readonly string[]): Letter {
  const root: Letter = { letter: '', ends: false, next: [] };
  for (const word of words) {
    let at = root;
    for (const c of word) { let to = at.next.find((n) => n.letter === c); if (to === undefined) at.next.push((to = { letter: c, ends: false, next: [] })); at = to; }
    at.ends = true;
  }
  return root;
}

/** Values put into a heap one after the other: each rises until the one above it is before it. */
export function heaped(values: readonly number[], kind: 'min' | 'max'): number[] {
  const all: number[] = [];
  const before = (a: number, b: number) => (kind === 'min' ? a < b : a > b);
  for (const v of values) {
    all.push(v);
    for (let i = all.length - 1; i > 0; ) { const up = (i - 1) >> 1; if (!before(all[i], all[up])) break; [all[i], all[up]] = [all[up], all[i]]; i = up; }
  }
  return all;
}

const isPrime = (n: number) => { if (n < 2) return false; for (let k = 2; k * k <= n; k++) if (n % k === 0) return false; return true; };
const shared = (a: number, b: number): number => (b === 0 ? a : shared(b, a % b));
/** Exact as long as `by` stays under 90 million: the primes here are below 200. */
const power = (base: number, exponent: number, by: number) => { let [out, b] = [1, base % by]; for (let e = exponent; e > 0; e = Math.floor(e / 2)) { if (e % 2 === 1) out = (out * b) % by; b = (b * b) % by; } return out; };
/** RSA with small primes: the open key, the private one, and a number locked and opened again. */
export function lock(p: number, q: number, message: number): { n: number; open: number; own: number; locked: number; back: number } | undefined {
  if (!isPrime(p) || !isPrime(q) || p === q) return undefined;
  const [n, round] = [p * q, (p - 1) * (q - 1)];
  if (message < 0 || message >= n) return undefined;
  let open = 3;
  while (open < round && shared(open, round) !== 1) open += 2;
  if (open >= round) return undefined;
  let own = 1;
  while ((own * open) % round !== 1) own++;
  const locked = power(message, open, n);
  return { n, open, own, locked, back: power(locked, own, n) };
}

/** A short fingerprint of a text (FNV-1a), as four signs. */
export function fingerprint(text: string): string {
  let h = 0x811c9dc5;
  for (let i = 0; i < text.length; i++) h = Math.imul(h ^ text.charCodeAt(i), 0x01000193) >>> 0;
  return ((h ^ (h >>> 16)) & 0xffff).toString(16).padStart(4, '0');
}
/** Every block carries the fingerprint of the one before it; one that was changed later no longer fits. */
export function chained(blocks: readonly string[], changed?: { at: number; to: string }): { text: string; before: string; own: string; fits: boolean }[] {
  let before = '0000';
  const all = blocks.map((text) => { const own = fingerprint(before + text); const b = { text, before, own, fits: true }; before = own; return b; });
  if (changed === undefined || all[changed.at] === undefined) return all;
  const at = all[changed.at];
  Object.assign(at, { text: changed.to, own: fingerprint(at.before + changed.to) });
  let broken = false;
  return all.map((b, i) => { broken ||= i > 0 && all[i - 1].own !== b.before; return { ...b, fits: !broken }; });
}
