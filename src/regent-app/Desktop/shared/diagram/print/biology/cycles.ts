// What goes round in nature: carbon, nitrogen, and a butterfly or a frog from
// egg to egg.
import type { MoreOf } from '../../kinds';
import { number, wrap } from '../lines';
import { type At, clamp, type Pen, Sheet, type Tone } from '../press';
import { beads, blob, body, type Box, branches, curve, drift, during, type Far, melt, noise, onto, oval, ring, round, stamp } from './shapes';
import { note } from './tags';

/** A tree with its roots, standing at a place. */
function tree(sheet: Sheet, x: number, ground: number, k: number): void {
  const crown: Far = melt(8, ...([[0, -112, 34], [-30, -86, 30], [30, -84, 30], [-16, -58, 26], [18, -56, 26]] as const).map(([a, b, r]) => oval(x + a * k, ground + b * k, r * k)));
  const box: Box = [x - 70 * k, ground - 150 * k, x + 70 * k, ground - 20 * k];
  body(sheet, crown, box, { rim: 0.86, fill: (d) => 0.34 + 0.34 * clamp(1 - d / 24) });
  for (const d of [-5, 0, 5]) sheet.row([[x + d, ground - 32 * k], [x + d, ground - 3]], { size: 0.86, every: 6.6 });
  for (const [a, seed] of [[0.55, 1], [1.57, 5], [2.6, 3]] as const) for (const { line, level } of branches([x + Math.cos(a) * 6, ground + 5], a, 20 * k, 3, 0.45, 0.8, seed)) sheet.row(line, { size: 0.72 - level * 0.16, every: 5.8 });
}
const soil = (sheet: Sheet, l: number, r: number, y: number, deep: number) => { sheet.row([[l, y], [r, y]], { size: 0.62, tone: 'soft' }); sheet.field([l, y + 6, r, y + deep], (x, yy) => 0.36 * Math.max(0, 1 - (yy - y) / deep) * clamp((x - l) / 40) * clamp((r - x) / 20), 'soft'); };

export function carboncycle(s: MoreOf<'carboncycle'>): Sheet {
  const sheet = new Sheet();
  const [ground, sea, sky] = [110, 150, -170];
  sheet.part(() => { sheet.live([-330, sky - 34, 330, sky + 26], (t, put) => { for (let i = 0; i < 30; i++) { const [dx, dy] = drift(i, t, 8); const x = ((noise(i, 1) * 660 + t * 5) % 660) - 330; if (Math.abs(x) < 136) continue; for (const [a, size] of [[-6.4, 0.72], [0, 1.05], [6.4, 0.72]] as const) put(x + a + dx * 0.4, sky - 22 + 40 * noise(i, 2) + dy * 0.5, size * clamp((330 - Math.abs(x)) / 40) * clamp((Math.abs(x) - 136) / 24), 'ink'); } }); sheet.text(0, sky - 12, 'Carbon dioxide in the air', { size: 18, weight: 670 }); sheet.text(0, sky + 12, `holds about ${number(s.air)} billion tonnes of carbon`, { size: 13, tone: 'soft' }); });
  sheet.part(() => soil(sheet, -340, 120, ground, 96));
  sheet.part(() => tree(sheet, -240, ground, 1));
  // Chimney and hall; the smoke drifts off.
  sheet.part(() => {
    const [fx, w] = [40, 86];
    for (let x = fx - w / 2; x <= fx + w / 2; x += 7.2) for (let y = ground - 6; y > ground - 44; y -= 7.2) sheet.dot(x, y, 0.86);
    for (const x of [fx + 14, fx + 21.2, fx + 28.4]) for (let y = ground - 46; y > ground - 96; y -= 7.2) sheet.dot(x, y, 0.86);
    for (let j = 0; j < 3; j++) for (let q = 0; q < 3; q++) sheet.dot(fx - w / 2 + 3.6 + j * 24 + q * 7.2 - 3.6, ground - 50 - q * 5.4, 0.8);
    sheet.live([fx - 50, -76, fx + 60, ground - 90], (t, put) => { for (let i = 0; i < 22; i++) { const k = (t * 0.16 + i / 22) % 1; put(fx + 16 + 13 * k * Math.sin(i * 2 + t * 0.4) - 26 * k, ground - 102 - 74 * k, (0.9 + 1.1 * k) * (1 - k) ** 0.6 * during(k, 0, 0.08), 'ink'); } });
  });
  sheet.part(() => { for (let i = 0; i < 26; i++) sheet.dot(-60 + (i % 13) * 13 + (i > 12 ? 6 : 0), ground + 62 + (i > 12 ? 10 : 0), 0.95); sheet.text(20, ground + 98, 'Coal, oil and gas', { size: 14, weight: 620 }); });
  sheet.part(() => {
    sheet.live([124, sea - 18, 340, sea + 84], (t, put) => { for (let j = 0; j < 9; j++) for (let x = 130; x <= 336; x += 8) put(x, sea - 8 + j * 10 + (3.6 - j * 0.3) * Math.sin(x / 20 + t * 1.3 - j * 0.7), (j === 0 ? 0.92 : 0.5 - j * 0.04) * clamp((340 - x) / 30), j === 0 ? 'ink' : 'soft'); });
    sheet.text(232, sea + 48, 'Sea', { size: 16, weight: 640 });
  });
  // How thick an arrow is tells how much goes that way each year.
  const flows: readonly (readonly [number, number, number, string, 1 | -1, Tone])[] = [[-300, sky + 44, -46, 'plants take in', 1, 'sea'], [-150, ground - 12, s.breath, 'breathing and rot', -1, 'ink'], [61, -30, s.burning, 'burning', -1, 'ink'], [180, sky + 44, s.seaIn, 'sea takes in', 1, 'sea'], [292, sea - 30, s.seaOut, 'sea gives off', -1, 'ink']];
  const most = Math.max(s.plants, s.breath, s.burning, s.seaIn, s.seaOut, 1e-9);
  flows.forEach(([x, y, raw, what, down, tone], i) => sheet.part(() => {
    const v = i === 0 ? s.plants : raw;
    const end = down === 1 ? (i === 0 ? -44 : sea - 34) : sky + 46;
    const wide = Math.max(1, Math.round(Math.sqrt(v / most) * 4.55));
    const tip = ((wide + 3) / 2) * 6;
    for (let j = 0; j < wide; j++) sheet.row([[x + (j - (wide - 1) / 2) * 7, y], [x + (j - (wide - 1) / 2) * 7, end - down * (tip + 6)]], { size: 0.66, tone, flow: true, every: 7 });
    for (let w = wide + 3, q = tip; w > 0; w -= 2, q -= 6) for (let j = 0; j < w; j++) sheet.dot(x + (j - (w - 1) / 2) * 7, end - down * q, 0.95, tone);
    const tx = x + (wide * 7) / 2 + (i === 0 ? 22 : 9);
    const mid = i === 2 ? -78 : (y + end) / 2 + (i === 0 ? -14 : 0);
    sheet.text(tx, mid, number(v), { size: 20, weight: 690, anchor: 'start', tone });
    note(sheet, tx, mid + 20, what, 78, { anchor: 'start' });
  }));
  const net = s.breath + s.burning + s.seaOut - s.plants - s.seaIn;
  sheet.part(() => { sheet.text(0, 252, `Each year the air ${net >= 0 ? 'gains' : 'loses'} about ${number(Number(Math.abs(net).toPrecision(2)))} billion tonnes of carbon`, { size: 17, weight: 650 }); sheet.text(0, 275, 'numbers in billion tonnes a year', { size: 13, tone: 'soft' }); });
  return sheet;
}

export function nitrogencycle(s: MoreOf<'nitrogencycle'>): Sheet {
  const sheet = new Sheet();
  const [ground, sky] = [20, -196];
  sheet.part(() => { sheet.live([-340, sky - 26, 340, sky + 28], (t, put) => { for (let i = 0; i < 40; i++) { const x = ((noise(i, 1) * 680 + t * 6) % 680) - 340; const [, dy] = drift(i, t, 4); if (Math.abs(x) < 120) continue; for (const a of [-3.7, 3.7]) put(x + a, sky - 20 + 42 * noise(i, 2) + dy, 0.95 * clamp((340 - Math.abs(x)) / 40) * clamp((Math.abs(x) - 120) / 24), 'ink'); } }); sheet.text(0, sky - 8, 'Nitrogen in the air', { size: 18, weight: 670 }); sheet.text(0, sky + 14, '78% of it, but plants cannot use it', { size: 13, tone: 'soft' }); });
  sheet.part(() => soil(sheet, -340, 340, ground, 210));
  // A clover-like plant with knots at its roots.
  sheet.part(() => {
    const pen = onto(sheet);
    for (const d of [-3.4, 3.4]) sheet.row([[d, ground], [d, ground - 92]], { size: 0.8, every: 6.6 });
    for (const [x, y, a] of [[0, -92, -1.57], [0, -70, -0.5], [0, -70, 3.64], [0, -36, -0.35], [0, -36, 3.5]] as const) { const at: At = [x, ground + y]; const [c, z] = [Math.cos(a), Math.sin(a)]; const line = curve(([[0, 0], [16, -13], [40, -15], [58, 0], [40, 15], [16, 13]] as const).map(([u, v]): At => [at[0] + u * c - v * z, at[1] + u * z + v * c]), true); body(sheet, blob(line), [at[0] - 64, at[1] - 64, at[0] + 64, at[1] + 40], { rim: 0.86, every: 6.8, fill: 0.5 }); }
    for (const [a, seed] of [[0.5, 2], [1.2, 4], [1.94, 6], [2.64, 8]] as const) for (const { line, level } of branches([0, ground + 4], a, 26, 3, 0.4, 0.8, seed)) { sheet.row(line, { size: 0.72 - level * 0.14, every: 6 }); if (level === 1) stamp(pen, round(5, 0.95, 4.6), ...line[1], 'sea'); }
  });
  const stop = (x: number, y: number, name: string, formula: string) => sheet.part(() => { sheet.chip(x, y, 118, 46, { r: 20, reach: 18, strong: 0.66 }); sheet.text(x, y - 9, name, { size: 16, weight: 660, clear: false }); sheet.text(x, y + 11, formula, { size: 13, tone: 'soft', clear: false, chem: true }); });
  const way = (line: readonly At[], tone: Tone, size = 0.56) => sheet.row(curve(line), { size, tone, arrow: true });
  const say = (x: number, y: number, name: string, more: string, anchor: 'start' | 'middle' | 'end' = 'middle', wide = 140) => { sheet.text(x, y, name, { size: 15, weight: 640, anchor }); if (s.labels) note(sheet, x, y + 19, more, wide, { anchor }); };
  stop(212, 126, 'Ammonium', 'NH4⁺');
  stop(0, 176, 'Nitrite', 'NO2⁻');
  stop(-212, 126, 'Nitrate', 'NO3⁻');
  sheet.part(() => { way([[-96, sky + 40], [-108, -70], [-84, 20], [-46, 46]], 'sea'); say(-116, -106, '1  Bacteria catch it', 'in the knots of clover and beans', 'end', 128); });
  sheet.part(() => { way([[64, -40], [150, -54], [216, -14], [226, 72]], 'ink'); say(198, -92, '2  Dung and dead leaves', 'fungi and bacteria take them apart', 'middle', 170); });
  sheet.part(() => { way([[138, 146], [110, 164], [86, 172]], 'sea'); way([[-86, 172], [-110, 164], [-138, 146]], 'sea'); say(0, 234, '3  Soil bacteria turn it into nitrate', 'step by step, with oxygen', 'middle', 240); });
  sheet.part(() => { way([[-140, 96], [-92, 84], [-52, 60]], 'sea', 0.7); if (s.labels) sheet.text(-132, 68, '4  Roots drink it', { size: 15, weight: 640, anchor: 'end' }); });
  sheet.part(() => { way([[-268, 82], [-308, 10], [-312, -90], [-300, sky + 44]], 'ink'); say(-296, -44, '5  Some goes back', 'by bacteria without air', 'start', 96); });
  // Now and then lightning does it too.
  const bolt: At[] = [[338, sky + 34], [318, -118], [334, -112], [308, -66], [324, -60], [314, -30]];
  sheet.part(() => sheet.live([300, sky + 26, 346, ground], (t, put) => { const k = (t + 0.2) % 3.6; const flash = k < 0.9 ? 0.5 + 0.5 * Math.abs(Math.cos(k * 14)) * (1 - k * 0.5) : Math.max(0, 0.4 - (k - 0.9)); if (flash > 0.02) for (const [x, y] of beads(bolt, 1, 6)) put(x, y, 1.1 * flash, 'sea'); }));
  return sheet;
}

const WING = curve([[4, -4], [24, -40], [62, -60], [86, -46], [80, -14], [48, 2], [10, 4]], true);
const HIND = curve([[6, 4], [44, 6], [66, 24], [58, 52], [32, 56], [10, 28]], true);
const BUTTERFLY: readonly (readonly [string, string, (put: Pen, x: number, y: number, t: number) => void])[] = [
  ['Egg', 'on a leaf', (put, x, y, t) => { leaf(put, x, y + 10); for (const [i, [a, b]] of ([[-20, 0], [0, -10], [20, -1], [1, 11]] as const).entries()) stamp(put, round(6, 1, 4.6), x + a, y + b + 0.6 * Math.sin(t * 2 + i), 'sea'); }],
  ['Caterpillar', 'eats and grows', (put, x, y, t) => { leaf(put, x, y + 26); for (let i = 0; i < 7; i++) { const arch = 10 * Math.max(0, Math.sin(t * 2.4 - i * 0.7)); const [cx, cy] = [x - 54 + i * 17.4, y - arch]; stamp(put, i === 6 ? round(10.5, 0.96, 5.4) : [...beads(ring(0, 0, 7.4), 0.86, 5.4), [0, 0, 0.95] as const], cx, cy, 'sea'); if (i === 6) put(cx + 4, cy - 3, 0.9, 'paper'); if (i < 6 && i % 2 === 1) for (const d of [-3, 3]) for (const h of [13, 18]) put(cx + d, cy + h, 0.7, 'ink'); if (i === 6) for (const d of [-1, 1]) for (let j = 0; j < 3; j++) put(cx + 6 + d * 3 + j * 2.6, cy - 13 - j * 4.4, 0.66, 'ink'); } }],
  ['Chrysalis', 'turns into something new', (put, x, y, t) => { for (let i = -7; i <= 7; i++) put(x + i * 7, y - 56 + 2 * Math.sin(i / 2), 1.05, 'ink'); const a = 0.1 * Math.sin(t * 1.4); stamp(put, SHELL, x, y - 52, 'sea', a); }],
  ['Butterfly', 'lays eggs again', (put, x, y, t) => { const open = 0.62 + 0.38 * Math.abs(Math.cos(t * 1.7)); for (const side of [-1, 1]) for (const line of [WING, HIND]) { for (const [a, b] of beads(line, 1, 6.6)) put(x + side * a * open, y + b, 0.92, 'sea'); const f = blob(line); for (let a = 8; a < 84; a += 8) for (let b = -56; b < 56; b += 8) if (f(a, b) < -7) put(x + side * a * open, y + b, 0.55, 'sea'); } for (let b = -20; b <= 30; b += 5.6) put(x, y + b, 1.2, 'ink'); for (const side of [-1, 1]) for (let j = 1; j < 5; j++) put(x + side * j * 3.6, y - 22 - j * 5.4, 0.62, 'ink'); }],
];
const SHELL = (() => { const line = curve([[0, 0], [9, 12], [19, 34], [17, 62], [6, 88], [0, 96], [-8, 86], [-15, 62], [-13, 34], [-6, 12]], true); const f = blob(line); const out = beads(line, 0.95, 6.4); for (let y = 6; y < 96; y += 7) for (let x = -14; x <= 14; x += 7) if (f(x, y) < -5.5) out.push([x, y, 0.62]); return out; })();
const LEAF = (() => { const line = curve([[-62, 0], [-30, -20], [20, -20], [62, 0], [20, 18], [-30, 18]], true); return [...beads(line, 0.72, 7), ...beads([[-56, 0], [56, 0]], 0.5, 7)]; })();
const leaf = (put: Pen, x: number, y: number) => stamp(put, LEAF, x, y, 'ink');
const toad = (put: Pen, x: number, y: number, t: number) => {
  const breath = 1 + 0.03 * Math.sin(t * 2.6);
  for (const [a, b] of beads(ring(0, 6, 30, 25), 1, 6.6)) put(x + a * breath, y + b * breath, 0.95, 'sea');
  for (let a = -24; a <= 24; a += 8) for (let b = -12; b <= 24; b += 8) if (((a / 24) ** 2 + ((b - 6) / 19) ** 2) < 1) put(x + a, y + b, 0.62, 'sea');
  for (const side of [-1, 1]) { stamp(put, round(7, 0.95, 4.8), x + side * 14, y - 22, 'ink'); for (const [px, py] of beads(curve([[side * 26, 14], [side * 50, 2], [side * 46, 26], [side * 30, 32], [side * 54, 36]]), 1, 6)) put(x + px, y + py, 0.95, 'sea'); for (const [px, py] of beads([[side * 18, 24], [side * 20, 38]], 1, 6)) put(x + px, y + py, 0.9, 'sea'); }
  for (let a = -9; a <= 9; a += 4.5) put(x + a, y - 1 - a * a * 0.03, 0.8, 'paper');
};
const swimmer = (legs: boolean) => (put: Pen, x: number, y: number, t: number) => { stamp(put, round(16, 0.95, 6), x - 24, y, 'sea'); put(x - 32, y - 5, 1.2, 'paper'); for (let i = 0; i < 13; i++) { const w = 7 * (1 - i / 13); const sy = y + (2 + i * 0.8) * Math.sin(t * 6 - i * 0.55); for (const d of w > 3 ? [-w, 0, w] : [0]) put(x - 6 + i * 5.6, sy + d, 0.8, 'sea'); } if (legs) for (const side of [-1, 1]) for (const [px, py] of beads([[-12, side * 14], [0, side * 26], [12, side * 22]], 1, 5.4)) put(x + px, y + py, 0.8, 'sea'); };
const FROG: typeof BUTTERFLY = [
  ['Spawn', 'eggs in the water', (put, x, y, t) => { for (const [i, [a, b]] of ([[-24, 0], [0, -12], [24, 0], [-12, 20], [14, 20], [-14, -26], [16, -28]] as const).entries()) { const [dx, dy] = drift(i, t, 1); stamp(put, beads(ring(0, 0, 12.4), 0.52, 6), x + a + dx, y + b + dy, 'ink'); stamp(put, round(3.4, 1, 3.4), x + a + dx, y + b + dy, 'sea'); } }],
  ['Tadpole', 'swims and has gills', swimmer(false)],
  ['With legs', 'lungs grow, the tail shrinks', swimmer(true)],
  ['Frog', 'lives on land and in water', toad],
];
export function metamorphosis(s: MoreOf<'metamorphosis'>): Sheet {
  const sheet = new Sheet();
  const stages = s.kind === 'frog' ? FROG : BUTTERFLY;
  const at: readonly At[] = [[0, -168], [206, 0], [0, 168], [-206, 0]];
  stages.forEach(([name, what, draw], i) => sheet.part(() => {
    const [x, y] = at[i];
    sheet.live([x - 92, y - 68, x + 92, y + 62], (t, put) => draw(put, x, y, t));
    sheet.text(x, y + 78, name, { size: 17, weight: 670 });
    if (s.labels) wrap(what, 150, 13, 2).forEach((l, k) => sheet.text(x, y + 98 + k * 16, l, { size: 13, tone: 'soft' }));
  }));
  const turns: readonly (readonly At[])[] = [[[98, -166], [160, -140], [196, -84]], [[196, 122], [160, 160], [102, 182]], [[-102, 182], [-160, 160], [-196, 122]], [[-196, -84], [-160, -140], [-98, -166]]];
  turns.forEach((l) => sheet.part(() => sheet.row(curve(l), { size: 0.6, arrow: true })));
  return sheet;
}
