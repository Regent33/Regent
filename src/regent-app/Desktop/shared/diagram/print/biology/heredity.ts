// What is passed on: a family with an inherited trait, two traits at once, and
// all chromosomes of a person side by side.
import type { MoreOf } from '../../kinds';
import type { Relative } from '../../kinds/biology';
import { cross } from '../../living';
import { width } from '../lines';
import { type At, clamp, Sheet, type Tone } from '../press';
import { beads, drift, during, mix, onto, ring, round, stamp, TAU } from './shapes';
import { note } from './tags';

const R = 18;
/** A square for a man, a circle for a woman; full when they have it, half when they carry it. */
function sign(sheet: Sheet, x: number, y: number, p: Pick<Relative, 'sex' | 'sick' | 'carrier'>): void {
  const pen = onto(sheet);
  const man = p.sex === 'm';
  const tone: Tone = p.sick ? 'sea' : 'ink';
  if (man) sheet.row([[x - R + 2, y - R + 2], [x + R - 2, y - R + 2], [x + R - 2, y + R - 2], [x - R + 2, y + R - 2], [x - R + 2, y - R + 2]], { size: 0.82, every: 6.4, tone });
  else stamp(pen, beads(ring(0, 0, R), 0.82, 6.4), x, y, tone);
  if (!p.sick && !p.carrier) return;
  if (p.sick && !man) return stamp(pen, round(R - 6, 0.95, 6), x, y, tone);
  const gap = p.sick ? 6.4 : 5.2;
  for (let dx = -1.5 * gap - (p.sick ? 0 : 3); dx <= (p.sick ? 10 : 0); dx += gap) for (let dy = -2 * gap; dy <= 2 * gap; dy += gap) if (Math.abs(dy) < 11.5 && (man || Math.hypot(dx, dy) < 13.4)) sheet.dot(x + dx, y + dy, 0.8, p.sick ? 'sea' : 'ink');
}
export function pedigree(s: MoreOf<'pedigree'>): Sheet {
  const sheet = new Sheet();
  const down = 128;
  // In places for one: a large family stands closer together.
  const places = (p: Relative): number => Math.max(p.partner === undefined ? 1 : 2.1, p.children.reduce((a, c) => a + places(c), 0));
  const step = Math.min(70, 800 / places(s.family));
  const wide = (p: Relative): number => places(p) * step;
  let deepest = 0;
  /** Draws one family and tells where its child of the house stands. */
  const draw = (p: Relative, left: number, deep: number, from?: At): void => {
    deepest = Math.max(deepest, deep);
    const [all, y] = [wide(p), deep * down];
    const mid = left + all / 2;
    const [x, px] = p.partner === undefined ? [mid, mid] : [mid - step / 2 - 3, mid + step / 2 + 3];
    sheet.part(() => {
      const sick = p.sick && from !== undefined;
      if (from !== undefined) sheet.row([from, [from[0], y - 52], [x, y - 52], [x, y - R - 5]], { size: sick ? 0.62 : 0.4, tone: sick ? 'sea' : 'soft', flow: sick });
      sign(sheet, x, y, p);
      if (p.name !== '') note(sheet, x, y + R + 15, p.name, step - 5, { most: 2 });
      if (p.partner === undefined) return;
      sheet.row([[x + R + 5, y], [px - R - 5, y]], { size: 0.5, every: 6 });
      sign(sheet, px, y, p.partner);
      if (p.partner.name !== '') note(sheet, px, y + R + 15, p.partner.name, step - 5, { most: 2 });
    });
    let at = left + (all - p.children.reduce((a, c) => a + wide(c), 0)) / 2;
    for (const c of p.children) { draw(c, at, deep + 1, [mid, y + (p.partner === undefined ? R + 6 : 6)]); at += wide(c); }
  };
  draw(s.family, 0, 0);
  const all = wide(s.family);
  sheet.part(() => { for (let i = 0; i <= deepest; i++) sheet.text(-42, i * down, ['I', 'II', 'III', 'IV', 'V'][i], { size: 16, weight: 640, tone: 'soft' }); });
  // What the signs mean, only for those that are used.
  const any = (f: (p: Relative) => boolean) => { const look = (p: Relative): boolean => f(p) || (p.partner !== undefined && look(p.partner)) || p.children.some(look); return look(s.family); };
  const signs = [{ sex: 'm' as const, says: 'man' }, { sex: 'f' as const, says: 'woman' }, ...(any((p) => p.sick) ? [{ sex: 'f' as const, sick: true, says: s.trait === '' ? 'has it' : s.trait }] : []), ...(any((p) => p.carrier && !p.sick) ? [{ sex: 'f' as const, carrier: true, says: 'carries it' }] : [])];
  const wides = signs.map((g) => width(g.says, 14) + 74);
  const start = all / 2 - (wides.reduce((a, b) => a + b, 0) - 60) / 2;
  sheet.part(() => signs.forEach((g, i) => { const x = start + wides.slice(0, i).reduce((a, b) => a + b, 0); const y = (deepest + 1) * down - 8; sign(sheet, x, y, { sex: g.sex, sick: g.sick ?? false, carrier: g.carrier ?? false }); sheet.text(x + 28, y, g.says, { size: 14, anchor: 'start' }); }));
  return sheet;
}

/** Mendel's peas: the first trait colours them, the second makes them smooth or wrinkled. */
function pea(sheet: Sheet, x: number, y: number, [first, second]: readonly [boolean, boolean], r = 16): void {
  const line = Array.from({ length: 71 }, (_, i): At => { const a = (i / 70) * TAU; const far = r * (second ? 1 : 0.94 + 0.17 * Math.cos(a * 6)); return [far * Math.cos(a), far * Math.sin(a)]; });
  stamp(onto(sheet), beads(line, 0.84, 6.2), x, y, first ? 'sea' : 'ink');
  stamp(onto(sheet), round(r - 6.4, first ? 0.95 : 0.4, 6), x, y, first ? 'sea' : 'ink');
}
export function dihybrid(s: MoreOf<'dihybrid'>): Sheet {
  const sheet = new Sheet();
  const { top, side, cells, counts } = cross(s.parents[0], s.parents[1]);
  const C = 84;
  const at = (i: number) => (i + 0.5) * C;
  sheet.part(() => { sheet.text(2 * C, -62, `Other parent: ${s.parents[1]}`, { size: 15, tone: 'soft' }); top.forEach((g, i) => { stamp(onto(sheet), beads(ring(0, 0, 20), 0.5, 6.6), at(i), -26); sheet.text(at(i), -26, g, { size: 17, weight: 660, clear: false }); }); });
  sheet.part(() => { sheet.lines(-66, 2 * C, ['One parent:', s.parents[0]], { size: 15, tone: 'soft', anchor: 'end' }); side.forEach((g, i) => { stamp(onto(sheet), beads(ring(0, 0, 20), 0.5, 6.6), -30, at(i)); sheet.text(-30, at(i), g, { size: 17, weight: 660, clear: false }); }); });
  cells.forEach((row, j) => sheet.part(() => row.forEach((c, i) => {
    if (j === 0) for (let d = 10; d < 4 * C; d += 8) if (i > 0) sheet.dot(i * C, d, 0.22, 'soft');
    if (j > 0) for (let d = 10; d < C; d += 8) sheet.dot(i * C + d, j * C, 0.22, 'soft');
    pea(sheet, at(i), at(j) - 9, c.strong);
    sheet.text(at(i), at(j) + 24, c.genes, { size: 14, weight: 600 });
  })));
  sheet.part(() => sheet.live([-34, -30, 4 * C, 4 * C], (t, put) => {
    // One of each parent meets in a square, square after square.
    const n = Math.floor(t / 1.5) % 16;
    const [i, j, k] = [n % 4, Math.floor(n / 4), (t / 1.5) % 1];
    const go = during(k, 0, 0.6);
    for (const [a, b] of [[[at(i), -10], [at(i), at(j) - 9]], [[-6, at(j) - 9], [at(i), at(j) - 9]]] as const) for (let q = 0; q < 4; q++) { const [x, y] = mix(a, b, Math.max(0, go - q * 0.05)); put(x, y, (1.5 - q * 0.34) * (1 - during(k, 0.62, 0.8)), 'sea'); }
    const glow = during(k, 0.5, 0.7) * (1 - during(k, 0.85, 1));
    stamp(put, beads(ring(0, 0, 25), 0.7 * glow, 7), at(i), at(j) - 9, 'sea');
  }));
  const kinds: [boolean, boolean][] = [[true, true], [true, false], [false, true], [false, false]];
  const name = ([a, b]: readonly [boolean, boolean]) => `${a ? s.traits[0].dominant : s.traits[0].recessive}, ${b ? s.traits[1].dominant : s.traits[1].recessive}`;
  const there = kinds.map((k, i) => ({ k, n: counts[i] })).filter((g) => g.n > 0);
  there.forEach(({ k, n }, i) => sheet.part(() => {
    const y = 2 * C + (i - (there.length - 1) / 2) * 76;
    pea(sheet, 4 * C + 52, y, k);
    sheet.text(4 * C + 82, y - 10, `${n} of 16`, { size: 18, weight: 690, anchor: 'start' });
    note(sheet, 4 * C + 82, y + 11, name(k), 176, { size: 14, anchor: 'start', most: 2 });
  }));
  return sheet;
}

/** Length and the place of the waist, in millions of letters (human genome GRCh38). */
const SIZES: Record<string, readonly [number, number]> = {
  1: [249, 123], 2: [242, 94], 3: [198, 91], 4: [190, 50], 5: [182, 49], 6: [171, 60], 7: [159, 60], 8: [145, 45], 9: [138, 43], 10: [134, 40], 11: [135, 53], 12: [133, 36], 13: [114, 18], 14: [107, 17], 15: [102, 19], 16: [90, 37], 17: [83, 25], 18: [80, 18], 19: [59, 26], 20: [64, 28], 21: [47, 12], 22: [51, 15], X: [156, 61], Y: [57, 10],
};
const KNOWN: Record<string, string> = { 13: 'Patau syndrome', 18: 'Edwards syndrome', 21: 'Down syndrome' };
const SEXES: Record<string, string> = { X: 'Turner syndrome', XXY: 'Klinefelter syndrome', XYY: 'XYY syndrome', XXX: 'Triple X syndrome' };
export function karyotype(s: MoreOf<'karyotype'>): Sheet {
  const sheet = new Sheet();
  const sexes = [...s.sex];
  const extra = Math.round(s.extra);
  const rows = [['1', '2', '3', '4', '5'], ['6', '7', '8', '9', '10', '11', '12'], ['13', '14', '15', '16', '17', '18'], ['19', '20', '21', '22', 'sex']];
  let base = 0;
  let seed = 0;
  rows.forEach((row) => {
    const long = (n: string) => SIZES[n][0] * 0.42;
    const high = Math.max(...row.map((n) => (n === 'sex' ? long('X') : long(n))));
    base += high;
    const low = base;
    row.forEach((n, i) => sheet.part(() => {
      const x = (i - (row.length - 1) / 2) * 92;
      const all = n === 'sex' ? sexes : Array.from({ length: Number(n) === extra ? 3 : 2 }, () => n);
      const odd = n === 'sex' ? SEXES[s.sex] !== undefined : all.length === 3;
      const first = seed;
      seed += all.length;
      sheet.live([x - 44, low - high - 6, x + 44, low + 6], (t, put) => all.forEach((c, k) => {
        const [lx, waist] = [x + (k - (all.length - 1) / 2) * 20, low - long(c) + SIZES[c][1] * 0.42];
        const turn = 0.05 * Math.sin(t * 0.9 + first + k * 2);
        const [dx, dy] = drift(first + k, t, 0.8);
        const rung = 6.3;
        for (let y = low - long(c) + 3, j = 0; y <= low; y += rung, j++) {
          const near = clamp(Math.abs(y - waist) / 7);
          // Dark and light bands, the same for both partners.
          const band = 0.62 + 0.4 * ((Math.sin(j * 2.1 + Number(SIZES[c][0])) + 1) / 2);
          for (const side of [-1, 1]) put(lx + dx + side * (1.4 + 2.2 * near) - (y - low + long(c) / 2) * turn, y + dy, band * (0.75 + 0.25 * near), odd ? 'sea' : 'ink');
        }
      }));
      sheet.text(x, low + 20, n === 'sex' ? sexes.join(' ') : n, { size: 15, weight: 640, tone: odd ? 'sea' : 'ink' });
    }));
    base += 52;
  });
  const many = 44 + sexes.length + (extra >= 1 && extra <= 22 ? 1 : 0);
  const why = KNOWN[extra] ?? (extra >= 1 && extra <= 22 ? `one chromosome ${extra} too many` : SEXES[s.sex]);
  sheet.part(() => sheet.text(0, base - 4, `${many} chromosomes${why === undefined ? '' : `: ${why}`}`, { size: 18, weight: 650 }));
  return sheet;
}
