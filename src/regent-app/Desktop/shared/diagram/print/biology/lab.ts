// Genes under control: a switch that sugar turns on, scissors that find their
// place, and copies that double.
import type { MoreOf } from '../../kinds';
import { asDna, asRna, partner } from '../../living';
import { type At, clamp, Sheet, type Tone } from '../press';
import { beads, body, type Box, drift, during, edge, grains, type Grains, melt, mix, oval, round, stamp } from './shapes';
import { note } from './tags';

/** The parts of the switch, from left to right, and what each is for. */
const PARTS = [['lacI', 'plan of the repressor', -344, -262], ['Promoter', 'polymerase starts here', -236, -152], ['Operator', 'repressor sits here', -138, -66], ['lacZ', 'splits lactose', -52, 78], ['lacY', 'lets lactose in', 92, 206], ['lacA', 'helps along', 220, 316]] as const;
const LOCK: Grains = (() => { const f = melt(10, oval(-15, -16, 15, 17), oval(15, -16, 15, 17), oval(0, -4, 20, 9)); const box: Box = [-34, -38, 34, 12]; return [...edge(f, box, 4).flatMap((l) => beads(l, 0.86, 6.6)), ...grains(f, box, 0.6, 6, 6.6)]; })();
const READER: Grains = (() => { const f = melt(18, oval(-10, -18, 26, 21), oval(18, -14, 20, 17)); const box: Box = [-44, -46, 46, 12]; return [...edge(f, box, 4).flatMap((l) => beads(l, 0.86, 6.6)), ...grains(f, box, 0.34, 6, 7)]; })();
export function operon(s: MoreOf<'operon'>): Sheet {
  const sheet = new Sheet();
  const dna = (y: number, on: boolean) => PARTS.forEach(([name, what, a, b], i) => sheet.part(() => {
    const gene = i > 2;
    const tone: Tone = gene && on ? 'sea' : 'ink';
    for (const d of [-4, 4]) for (let x = a + 3; x <= b; x += 8) sheet.dot(x, y + d, gene || i === 0 ? 0.98 : 0.6, tone);
    if (i < PARTS.length - 1) for (let x = b + 5; x < PARTS[i + 1][2]; x += 7) for (const d of [-4, 4]) sheet.dot(x, y + d, 0.36, 'soft');
    const w = b - a + 12;
    sheet.text((a + b) / 2, y + 26, name, { size: 15, weight: 650, italic: name.startsWith('lac') });
    if (s.labels && !on) note(sheet, (a + b) / 2, y + 45, what, w + 6, { most: 2 });
  }));
  sheet.part(() => { sheet.text(-344, -118, 'No lactose: off', { size: 18, weight: 680, anchor: 'start' }); if (s.labels) sheet.text(-344, -96, 'The repressor blocks the way, nothing is read', { size: 14, tone: 'soft', anchor: 'start' }); });
  dna(0, false);
  sheet.part(() => {
    sheet.live([-250, -60, -56, 14], (t, put) => {
      const push = 3.4 * Math.max(0, Math.sin(t * 2.2));
      stamp(put, READER, -192 + push, -12, 'ink');
      stamp(put, LOCK, -100, -12 + 0.6 * Math.sin(t * 5), 'ink');
    });
  });
  const low = 224;
  sheet.part(() => { sheet.text(-344, low - 130, 'Lactose is there: on', { size: 18, weight: 680, anchor: 'start', tone: 'sea' }); if (s.labels) sheet.text(-344, low - 108, 'It pulls the repressor off, and the genes are read', { size: 14, tone: 'soft', anchor: 'start' }); });
  dna(low, true);
  sheet.part(() => {
    const sugar = round(6, 0.95, 5.5);
    sheet.live([-250, low - 118, 330, low + 6], (t, put) => {
      const [dx, dy] = drift(3, t, 4);
      stamp(put, LOCK, -84 + dx, low - 50 + dy, 'soft', 0.24);
      for (const d of [-15, 15]) stamp(put, sugar, -84 + dx + d + 5, low - 67 + dy + d * 0.24, 'sea');
      const k = ((t + 2.6) % 6.4) / 6.4;
      const x = mix([-192, 0], [292, 0], during(k, 0, 0.92))[0];
      const show = during(k, 0, 0.05) * (1 - during(k, 0.93, 1));
      stamp(put, READER, x, low - 12, 'ink', 0, 1, show);
      // The copy hangs out behind and grows with every letter read.
      const long = Math.max(0, x + 52);
      for (let i = 0; i < long / 7; i++) put(x - 34 - i * 5.4, low - 40 - 26 * (1 - Math.exp(-i / 9)) - 5 * Math.sin(i * 0.62 - t * 2), 0.86 * show, 'sea');
    });
  });
  sheet.part(() => sheet.text(0, low + 66, 'The copy tells the cell to build enzymes that use lactose', { size: 16, weight: 620 }));
  return sheet;
}

/** A real place in the human gene EMX1, often used to test the scissors. */
const EMX1 = 'GAGTCCGAGCAGAAGAAGAAGGGCTCCCA';
export function crispr(s: MoreOf<'crispr'>): Sheet {
  const sheet = new Sheet();
  const own = asDna(s.dna);
  /** The guide is 20 letters, and right after its place stand any letter and two G. */
  const find = (d: string) => { for (let i = 20; i + 2 < d.length; i++) if (d[i + 1] === 'G' && d[i + 2] === 'G') return i; return -1; };
  const dna = find(own) < 0 ? EMX1 : own;
  const pam = find(dna);
  const [n, low] = [dna.length, partner(dna)];
  const step = Math.min(23, 700 / n);
  const x = (i: number) => (i - (n - 1) / 2) * step;
  const at = (x(pam - 4) + x(pam - 3)) / 2;
  const [l, r] = [x(pam - 20), x(pam + 2)];
  const cas = melt(60, oval((l + r) / 2 - 90, 44, (r - l) / 2 - 40, 92), oval((l + r) / 2 + 100, 34, (r - l) / 2 - 80, 104));
  const box: Box = [l - 50, -96, r + 60, 160];
  sheet.part(() => { body(sheet, cas, box, { rim: 0.7, every: 7.4, tone: 'ink' }); sheet.text((l + r) / 2, -44, 'Cas9', { size: 17, weight: 660 }); sheet.text((l + r) / 2, -24, 'the scissors', { size: 13, tone: 'soft' }); });
  [...dna].forEach((_, i) => {
    if (i % 5 !== 0) return;
    sheet.part(() => {
      for (let j = i; j < Math.min(n, i + 5); j++) {
        const inside = pam > j && j >= pam - 20;
        const sign = j >= pam && pam + 3 > j;
        sheet.text(x(j), 10, dna[j], { size: 17, weight: sign ? 740 : 620, tone: sign ? 'sea' : 'ink' });
        sheet.text(x(j), 98, low[j], { size: 17, weight: 620 });
        if (inside) { sheet.text(x(j), 54, asRna(dna[j]), { size: 17, weight: 680, tone: 'sea' }); for (const y of [72, 80]) sheet.dot(x(j), y, 0.42, 'soft'); }
        else for (const y of [28, 37, 46, 55, 64, 73, 82]) sheet.dot(x(j), y, 0.36, 'soft');
      }
    });
  });
  sheet.part(() => { sheet.row([[l - 6, 36], [x(pam - 1) + 6, 36]], { size: 0.6, tone: 'sea', every: 7, flow: true }); });
  sheet.part(() => {
    // The cut goes through both strands, three letters before the sign.
    sheet.live([at - 26, -14, at + 26, 122], (t, put) => {
      const k = (t % 3.2) / 3.2;
      const snap = during(k, 0.1, 0.18);
      for (const [y, s0] of [[-8, 1], [118, -1]] as const) for (let j = 0; j < 8; j++) { const y1 = y + s0 * j * 5.6; for (const side of [-1, 1]) put(at + side * (1 - snap) * (9 - j) * 1.3, y1, 0.86, 'sea'); }
      for (let j = 0; j < 9; j++) { const a = (j / 9) * 6.283; const far = 8 + 22 * during(k, 0.16, 0.6); for (const y of [10, 98]) put(at + far * Math.cos(a), y + far * 0.72 * Math.sin(a), 0.7 * (1 - during(k, 0.3, 0.6)) * snap, 'sea'); }
    });
  });
  const says = [['Find', `the guide looks for its 20 letters next to ${dna.slice(pam, pam + 3)}`], ['Cut', 'both strands, 3 letters before it'], ['Repair', s.gene === '' ? 'the cell joins the ends, and the gene is off or changed' : `the cell joins the ends, and ${s.gene} is off or changed`]];
  says.forEach(([name, what], i) => sheet.part(() => {
    const mid = (i - 1) * 236;
    sheet.text(mid, 196, `${i + 1}  ${name}`, { size: 17, weight: 670 });
    if (s.gene.length < 25) note(sheet, mid, 219, what, 196, { size: 14 });
  }));
  return sheet;
}

/** 1,073,741,824 as "1.07 billion". */
const words = (v: number): string => { const [by, name] = v >= 1e15 ? [1e15, 'quadrillion'] : v >= 1e12 ? [1e12, 'trillion'] : v >= 1e9 ? [1e9, 'billion'] : v >= 1e6 ? [1e6, 'million'] : [1, '']; return by === 1 ? Math.round(v).toLocaleString('en-US') : `${Number((v / by).toPrecision(3))} ${name}`; };
const HEAT = [[95, 'The strands part'], [55, 'Primers dock on'], [72, 'Both are filled up']] as const;
export function pcr(s: MoreOf<'pcr'>): Sheet {
  const sheet = new Sheet();
  const [cycles, start] = [Math.round(s.cycles), Math.round(s.start)];
  const y = (c: number) => 200 - (c - 40) * 3.1;
  // One round of heat, cold and warm, again and again.
  const line: At[] = [[0, y(72)], [22, y(95)], [124, y(95)], [152, y(55)], [254, y(55)], [276, y(72)], [378, y(72)]];
  sheet.part(() => { sheet.row(line, { size: 0.74, every: 7.4 }); });
  HEAT.forEach(([c, what], i) => sheet.part(() => {
    const [mx, my] = [[73, 203, 327][i], y(c)];
    sheet.text(mx, my - 22, `${c} °C`, { size: 17, weight: 670 });
    note(sheet, mx, my + 22, what, i === 1 ? 118 : 92);
  }));
  sheet.part(() => {
    const long = line.slice(1).map((p, i) => Math.hypot(p[0] - line[i][0], p[1] - line[i][1]));
    const all = long.reduce((a, b) => a + b, 0);
    sheet.live([-6, y(95) - 6, 384, y(55) + 6], (t, put) => { for (let j = 0; j < 4; j++) { let want = (((t + 0.4) % 4.8) / 4.8 - j * 0.014) * all; if (want < 0) continue; let i = 0; while (i < long.length - 1 && want > long[i]) want -= long[i++]; const [px, py] = mix(line[i], line[i + 1], clamp(want / long[i])); put(px, py, 1.9 - j * 0.35, 'sea'); } });
    sheet.text(189, 226, 'One round takes a few minutes', { size: 14, tone: 'soft' });
  });
  // Every round each double strand becomes two, half old and half new.
  const [mid, wide] = [556, 284];
  const shown = Math.min(5, cycles + 1);
  for (let g = 0; g < shown; g++) sheet.part(() => {
    const [n, gy] = [2 ** g, -6 + g * 52];
    const w = Math.min(64, wide / n - 8);
    for (let i = 0; i < n; i++) {
      const cx = mid + (i - (n - 1) / 2) * (wide / n);
      const old = g === 0 ? 'both' : i === 0 ? 'top' : i === n - 1 ? 'low' : '';
      for (let dx = -w / 2; dx <= w / 2; dx += Math.max(5.4, Math.min(7, w / 3))) {
        sheet.dot(cx + dx, gy - 6, 0.84, old === 'both' || old === 'top' ? 'ink' : 'sea');
        sheet.dot(cx + dx, gy + 6, 0.84, old === 'both' || old === 'low' ? 'ink' : 'sea');
      }
      if (g + 1 < shown) for (const d of [-1, 1]) for (const k of [0.36, 0.52, 0.68]) sheet.dot(cx + d * k * (wide / n / 4), gy + k * 52, 0.34, 'soft');
    }
    sheet.text(mid + wide / 2 + 14, gy, words(start * n), { size: 15, weight: 640, anchor: 'start' });
  });
  sheet.part(() => { const made = start * 2 ** cycles; sheet.text(370, 282, `After ${cycles} ${cycles === 1 ? 'round' : 'rounds'}: ${words(made)} copies`, { size: 20, weight: 690 }); });
  return sheet;
}
