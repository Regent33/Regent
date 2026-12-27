// Atoms: their shells with electrons on their way, the boxes those electrons
// stand in, and the whole table with the elements you talk about.
import { element, ELEMENTS, neutronsOf, orbitalsOf, placeOf, shellsOf } from '../elements';
import type { MoreOf } from '../kinds';
import { Sheet } from './press';

const TAU = 2 * Math.PI;
const some = (said: string) => element(said) ?? ELEMENTS[5];

export function atom(s: MoreOf<'atom'>): Sheet {
  const sheet = new Sheet();
  const e = some(s.element);
  const shells = shellsOf(e.z);
  const n = s.neutrons ?? neutronsOf(e.z);
  const gap = Math.min(42, 176 / shells.length);
  const core = Math.min(38, 14 + Math.sqrt(e.z + n) * 2.6);
  const radius = (i: number) => core + 16 + gap * (i + 0.6);
  sheet.part(() => {
    // Protons and neutrons packed like seeds.
    const all = Math.min(e.z + n, 120);
    for (let i = 0; i < all; i++) { const [r, a] = [core * Math.sqrt((i + 0.4) / all), i * 2.39996]; sheet.dot(r * Math.cos(a), r * Math.sin(a), 0.92, i % (all / Math.max(1, Math.round((all * e.z) / (e.z + n)))) < 1 ? 'sea' : 'ink'); }
  });
  shells.forEach((many, i) => sheet.part(() => {
    const r = radius(i);
    const ring = Math.round((TAU * r) / 9);
    for (let k = 0; k < ring; k++) sheet.dot(r * Math.cos((TAU * k) / ring), r * Math.sin((TAU * k) / ring), 0.26, 'soft');
    sheet.live([-r - 8, -r - 8, r + 8, r + 8], (t, pen) => { for (let k = 0; k < many; k++) { const a = (TAU * k) / many + (t * 0.9) / (1 + i * 0.7) * (i % 2 === 0 ? 1 : -1); pen(r * Math.cos(a), r * Math.sin(a), 1.45, i === shells.length - 1 ? 'sea' : 'ink'); } });
  }));
  const x = radius(shells.length - 1) + 48;
  sheet.part(() => {
    sheet.text(x, -78, e.sign, { size: 66, weight: 700, anchor: 'start' });
    sheet.text(x, -28, e.name, { size: 21, weight: 640, anchor: 'start' });
  });
  [['Protons', e.z], ['Neutrons', n], ['Electrons', shells.join(', ')]].forEach(([name, value], i) => sheet.part(() => {
    sheet.text(x, 14 + i * 30, String(name), { size: 16, tone: 'soft', anchor: 'start' });
    sheet.text(x + 96, 14 + i * 30, String(value), { size: 18, weight: 650, anchor: 'start' });
  }));
  return sheet;
}

/** Hund's rule: every box of an orbital gets one arrow up before any gets its second. */
export function orbitals(s: MoreOf<'orbitals'>): Sheet {
  const sheet = new Sheet();
  const e = some(s.element);
  const all = orbitalsOf(e.z);
  let [x, y] = [0, 0];
  all.forEach((o, i) => {
    const boxes = o.room / 2;
    const w = boxes * 46;
    if (i > 0 && x + w > 560) [x, y] = [0, y + 104];
    const [left, top] = [x, y];
    sheet.part(() => {
      for (let b = 0; b < boxes; b++) {
        const l = left + b * 46;
        const full = o.electrons >= boxes + b + 1;
        sheet.row([[l + 2, top], [l + 42, top], [l + 42, top + 44], [l + 2, top + 44], [l + 2, top]], { size: 0.36, every: 7, tone: 'soft' });
        if (o.electrons > b) sheet.row([[l + (full ? 14 : 22), top + 36], [l + (full ? 14 : 22), top + 9]], { size: 0.6, every: 6, tone: 'sea', arrow: true });
        if (full) sheet.row([[l + 30, top + 8], [l + 30, top + 35]], { size: 0.6, every: 6, tone: 'ink', arrow: true });
      }
      sheet.text(left + w / 2 - 2, top + 64, `${o.name}`, { size: 17, weight: 640 });
    });
    x += w + 26;
  });
  sheet.part(() => sheet.text(0, y + 112, `${e.name}: ${all.map((o) => `${o.name}${[...String(o.electrons)].map((d) => '⁰¹²³⁴⁵⁶⁷⁸⁹'[+d]).join('')}`).join(' ')}`, { size: 18, weight: 600, anchor: 'start' }));
  return sheet;
}

export function periodic(s: MoreOf<'periodic'>): Sheet {
  const sheet = new Sheet();
  const lit = new Set(s.elements.map((e) => element(e)?.z));
  const [w, h] = [40, 42];
  for (let row = 1; row <= 10; row++) sheet.part(() => {
    for (const e of ELEMENTS) {
      const [c, r] = placeOf(e.z);
      if (r !== row) continue;
      const [x, y] = [c * w, r * h - (r > 8 ? 12 : 0)];
      if (lit.has(e.z)) {
        sheet.chip(x, y, 34, 34, { fill: 'sea', r: 9, reach: 16, strong: 0.7 });
        sheet.text(x, y, e.sign, { size: 16, weight: 680, tone: 'paper', clear: false });
      } else {
        for (const [a, b] of [[-13, -13], [13, -13], [-13, 13], [13, 13]] as const) sheet.dot(x + a, y + b, 0.34, 'soft');
        sheet.text(x, y, e.sign, { size: 13, tone: 'soft', clear: false });
      }
    }
  });
  const named = ELEMENTS.filter((e) => lit.has(e.z)).slice(0, 6);
  if (named.length > 0) sheet.part(() => named.forEach((e, i) => sheet.text(w * 3.4 + Math.floor(i / 3) * 170, h * 0.9 + (i % 3) * 26, `${e.sign}  ${e.name}, ${e.z}`, { size: 16, weight: 600, anchor: 'start' })));
  return sheet;
}
