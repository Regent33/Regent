// Plants on their way up: a bean that sprouts, and the pipes that carry water
// and sugar through a tree.
import type { MoreOf } from '../../kinds';
import { type At, clamp, type Pen, Sheet } from '../press';
import { beads, body, type Box, branches, curve, drift, during, grains, melt, mix, noise, onto, oval, ring, round, stamp, TAU } from './shapes';
import { note } from './tags';

const BEAN = (() => { const f = melt(8, oval(-7, 0, 13, 10, 0.3), oval(7, 0, 13, 10, -0.3)); return [...beads(ring(0, 0, 19, 11.5), 0.95, 6.2), ...grains(f, [-22, -14, 22, 14], 0.9, 4.4, 6)]; })();
const HALF = [...beads(ring(0, 0, 15, 7.6), 0.95, 5.8), ...beads([[-9, 0], [9, 0]], 0.95, 5.8)];
const LEAF = (() => { const line = curve([[0, 0], [12, -11], [30, -13], [48, -5], [54, 0], [48, 5], [30, 13], [12, 11]], true); return [...beads(line, 0.86, 6.2), ...beads([[2, 0], [46, 0]], 0.62, 6)]; })();
/** A bean plant; `g` is how far it has come, from 0 (a seed) to 4 (first leaves). */
function bean(put: Pen, x: number, g: number, sway: number): void {
  const seed = 44;
  const down = 74 * during(g, 0.25, 1.7);
  if (down > 1) {
    for (let y = 0; y <= down; y += 6) put(x + 2.5 * Math.sin(y / 11), seed + 8 + y, 1.05 - (0.45 * y) / 80, 'ink');
    for (const [at, side] of [[18, -1], [28, 1], [40, -1], [50, 1]] as const) { const long = clamp((down - at) / 40) * 30; for (let q = 5; q <= long; q += 5.6) put(x + side * q, seed + 8 + at + q * 0.5, 0.55, 'ink'); }
  }
  const high = 142 * during(g, 1.1, 3);
  const hook = 1 - during(g, 2.2, 3);
  const bend = (y: number) => sway * 5 * clamp(y / 140) ** 2;
  for (let y = 0; y < high; y += 6.2) put(x + bend(y), seed - y, 1.05, 'ink');
  // Bent while it pushes through the soil, straight in the light.
  const r = 11 * hook * during(g, 1.2, 1.6);
  const [tx, ty] = [x + bend(high), seed - high];
  if (r > 1) for (let i = 0; i <= 5; i++) { const a = Math.PI + (i / 5) * Math.PI * hook; put(tx + r + r * Math.cos(a), ty + r * Math.sin(a), 1.05, 'ink'); }
  const open = during(g, 2.5, 3.2);
  if (g < 1.25) stamp(put, BEAN, x, seed, 'sea', 0, 1);
  else for (const side of [-1, 1]) { const a = side * (1.45 - 1.1 * open); stamp(put, HALF, tx + 2 * r + side * (4 + 11 * open), ty + 12 - 14 * open, 'sea', side < 0 ? -a : Math.PI - a, 1 - 0.18 * during(g, 3.2, 4)); }
  const top = 46 * during(g, 3, 4);
  for (let y = 6; y < top; y += 6.2) put(tx + sway, ty - y, 0.9, 'ink');
  const grown = during(g, 3.1, 4);
  if (grown > 0.05) for (const side of [-1, 1]) stamp(put, LEAF, tx + sway, ty - top, 'ink', side < 0 ? Math.PI + 0.42 + sway * 0.05 : -0.42 + sway * 0.05, grown);
}
const STAGES = [['Seed', 'drinks water and swells'], ['Root', 'comes first and holds on'], ['Stem', 'pushes up, still bent'], ['Seed leaves', 'feed it from what was stored'], ['First leaves', 'now it lives on light']] as const;
export function germination(s: MoreOf<'germination'>): Sheet {
  const sheet = new Sheet();
  const [step, half] = [146, 2 * 146 + 66];
  sheet.part(() => {
    sheet.row([[-half, 0], [half, 0]], { size: 0.7, tone: 'soft' });
    sheet.field([-half, 6, half, 142], (x, y) => 0.36 * Math.max(0, 1 - y / 150) * clamp((half - Math.abs(x)) / 40), 'soft');
  });
  STAGES.forEach(([name, what], i) => sheet.part(() => {
    const x = (i - 2) * step;
    sheet.live([x - 66, -164, x + 66, 142], (t, put) => {
      // Each grows from the one before into its own; then they stand in the wind.
      const k = (t + 6) % 15;
      bean(put, x, Math.max(0, i - 0.8 * (1 - during(k, i * 0.5, i * 0.5 + 3.4))), Math.sin(t * 0.9 + i));
      if (i === 0) for (let j = 0; j < 6; j++) { const q = (t * 0.2 + j / 6) % 1; const a = 0.5 + j * 1.05; const far = 46 - 24 * q; put(x + far * Math.cos(a), 44 + far * 0.8 * Math.sin(a), 1.05 * during(q, 0, 0.2) * (1 - during(q, 0.8, 1)), 'sea'); }
    });
    if (s.days[i] !== undefined) sheet.text(x, 162, s.days[i], { size: 13, tone: 'soft' });
    const y = s.days.length > 0 ? 186 : 170;
    sheet.text(x, y, name, { size: 16, weight: 650 });
    if (s.labels) note(sheet, x, y + 22, what, 122);
  }));
  // The sun goes over it, day after day.
  sheet.part(() => { sheet.live([-half, -262, half, -160], (t, put) => { const k = ((t + 3) % 10) / 10; const a = Math.PI * (1 - k); const [x, y] = [Math.cos(a) * (half - 40), -196 - 40 * Math.sin(a)]; const show = during(k, 0, 0.08) * (1 - during(k, 0.92, 1)); stamp(put, round(13, 0.95, 6.5), x, y, 'sea', 0, 1, show); for (let i = 0; i < 10; i++) put(x + 22 * Math.cos((i * TAU) / 10 + t * 0.2), y + 22 * Math.sin((i * TAU) / 10 + t * 0.2), 0.62 * show, 'sea'); }); });
  return sheet;
}

export function sap(s: MoreOf<'sap'>): Sheet {
  const sheet = new Sheet();
  const pen = onto(sheet);
  // The whole tree, small.
  const [tx, ground] = [-264, 120];
  const crown = melt(8, ...([[0, -118, 40], [-38, -86, 36], [38, -84, 36], [-22, -50, 32], [24, -48, 32]] as const).map(([x, y, r]) => oval(tx + x, y, r)));
  const tree: Box = [tx - 90, -170, tx + 90, ground + 10];
  sheet.part(() => { body(sheet, crown, tree, { rim: 0.86, fill: (d) => 0.3 + 0.36 * clamp(1 - d / 30) }); });
  sheet.part(() => { for (const x of [-10, 10]) sheet.row([[tx + x, -16], [tx + x, ground - 4]], { size: 0.8 }); sheet.row([[tx - 88, ground], [tx + 88, ground]], { size: 0.5, tone: 'soft' }); for (const [a, seed] of [[0.6, 1], [1.57, 5], [2.54, 3]] as const) for (const { line, level } of branches([tx + Math.cos(a) * 8, ground + 4], a, 26, 3, 0.45, 0.8, seed)) sheet.row(line, { size: 0.8 - level * 0.18, every: 6 }); });
  sheet.part(() => sheet.live([tx - 90, -190, tx + 90, ground + 70], (t, put) => {
    for (let i = 0; i < 12; i++) { const k = (t * 0.08 + i / 12) % 1; const goal: At = [tx + (noise(i, 1) - 0.5) * 120, -60 - 80 * noise(i, 2)]; const [x, y]: At = k < 0.62 ? [tx - 4 + 14 * (1 - during(k, 0, 0.16)) * (noise(i, 4) - 0.5), ground + 50 - (ground + 60) * (k / 0.62)] : mix([tx - 4, -10], goal, (k - 0.62) / 0.38); put(x, y, 1.3 * during(k, 0, 0.06) * (1 - during(k, 0.9, 1)), 'sea'); }
    for (let i = 0; i < 6; i++) { const k = (t * 0.06 + i / 6) % 1; put(tx + 4, -14 + (ground + 40) * k, 1.1 * during(k, 0, 0.08) * (1 - during(k, 0.9, 1)), 'ink'); }
  }));
  sheet.part(() => { sheet.dot(tx + 10, 40, 1.4); sheet.row([[tx + 18, 38], [-116, -132]], { size: 0.32, tone: 'soft', every: 7 }); sheet.row([[tx + 18, 44], [-116, 130]], { size: 0.32, tone: 'soft', every: 7 }); });
  // The two kinds of pipes from close by.
  const [xy, ph, top, low] = [-66, 42, -140, 140];
  const six = ring(0, 0, 6.6, 6.6, 0, 0, TAU, 6).slice(0, 6);
  sheet.part(() => {
    for (const d of [-26, 26]) sheet.row([[xy + d, top], [xy + d, low]], { size: 1.1, every: 8 });
    // Rings of wood keep it open.
    for (let y = top + 18; y < low; y += 28) for (const d of [-20, -14, 14, 20]) sheet.dot(xy + d, y + Math.abs(d) * -0.2, 0.62);
    sheet.live([xy - 24, top - 6, xy + 24, low + 6], (t, put) => { for (let i = 0; i < 34; i++) { const k = (i / 34 + t * 0.09) % 1; const [dx] = drift(i, t, 3); put(xy + (noise(i, 1) - 0.5) * 26 + dx, low - (low - top) * k, 1.3 * during(k, 0, 0.05) * (1 - during(k, 0.95, 1)), 'sea'); } });
    sheet.text(xy, low + 28, 'Xylem', { size: 17, weight: 670, tone: 'sea' }); if (s.labels) note(sheet, xy, low + 50, 'water goes up, pulled by the leaves', 104);
  });
  sheet.part(() => {
    for (const d of [-20, 20]) sheet.row([[ph + d, top], [ph + d, low]], { size: 0.66, every: 7 });
    // Sieves between the cells, and a small helper cell beside each.
    for (const y of [-74, 0, 74]) for (const d of [-13, -4.4, 4.4, 13]) sheet.dot(ph + d, y, 0.95);
    for (const y of [-108, -37, 37, 108]) { stamp(pen, beads(ring(0, 0, 7.6, 26), 0.56, 6), ph + 30, y); sheet.dot(ph + 30, y, 1.2); }
    sheet.live([ph - 22, top - 8, ph + 22, low + 8], (t, put) => { for (let i = 0; i < 8; i++) { const up = i % 3 === 2; const k = (i / 8 + t * 0.05) % 1; const y = up ? low - (low - top) * k : top + (low - top) * k; const x = ph + (i % 2 === 0 ? -7 : 7); for (const [a, b] of six) put(x + a, y + b, 0.8 * during(k, 0, 0.05) * (1 - during(k, 0.95, 1)), 'ink'); } });
    sheet.text(ph, low + 28, 'Phloem', { size: 17, weight: 670 }); if (s.labels) note(sheet, ph, low + 50, 'sugar goes wherever it is needed', 104);
  });
  // Where they lie: in a ring in the stem, as a star in the middle of the root.
  const R = 58;
  const disc = (cy: number, name: string, what: string, draw: (cx: number) => void) => sheet.part(() => { const cx = 200; sheet.row(ring(cx, cy, R), { size: 0.92, every: 7.6 }); draw(cx); sheet.text(cx + R + 18, cy - 8, name, { size: 16, weight: 650, anchor: 'start' }); if (s.labels) note(sheet, cx + R + 18, cy + 13, what, 96, { anchor: 'start' }); });
  disc(-78, 'Young stem', 'pipes in a ring', (cx) => { for (let i = 0; i < 8; i++) { const a = (i / 8) * TAU; const at = (r: number, o = 0): At => [cx + r * Math.cos(a) - o * Math.sin(a), -78 + r * Math.sin(a) + o * Math.cos(a)]; for (const [r, o] of [[29, 0], [34, -3.4], [34, 3.4]]) sheet.dot(...at(r, o), 0.95, 'sea'); for (const [r, o] of [[42, -4], [42, 4], [46, 0]]) sheet.dot(...at(r, o), 0.72); } });
  disc(78, 'Root', 'a star in the middle', (cx) => { sheet.row(ring(cx, 78, 27), { size: 0.42, tone: 'soft', every: 6 }); for (let i = 0; i < 4; i++) { const a = (i / 4) * TAU + 0.785; for (const r of [6, 13, 20]) sheet.dot(cx + r * Math.cos(a), 78 + r * Math.sin(a), 1.05, 'sea'); const b = a + 0.785; for (const o of [-3.4, 3.4]) sheet.dot(cx + 17 * Math.cos(b) - o * Math.sin(b), 78 + 17 * Math.sin(b) + o * Math.cos(b), 0.8); } sheet.dot(cx, 78, 1.05, 'sea'); });
  return sheet;
}
