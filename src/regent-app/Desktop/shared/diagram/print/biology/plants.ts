// How plants live: sugar out of light, a leaf from within, and a flower cut open.
import type { MoreOf } from '../../kinds';
import { type At, clamp, Sheet, type Tone } from '../press';
import { along, beads, blob, body, type Box, branches, curve, drift, during, melt, mix, noise, onto, oval, ring, round, smooth, stamp, TAU, tube } from './shapes';
import { meant, type Named, note, tags } from './tags';

/** A leaf that starts at `at` and points along `turn`: its edge, and its middle vein. */
const leafLine = (at: At, turn: number, long: number, wide: number): At[] => { const [c, z] = [Math.cos(turn), Math.sin(turn)]; const put = (u: number, v: number): At => [at[0] + u * long * c - v * wide * z, at[1] + u * long * z + v * wide * c]; return curve([put(0, 0), put(0.22, -0.4), put(0.55, -0.5), put(0.84, -0.26), put(1, 0), put(0.84, 0.26), put(0.55, 0.5), put(0.22, 0.4)], true); };
const vein = (at: At, turn: number, long: number, k = 0.9): At[] => [at, [at[0] + Math.cos(turn) * long * k, at[1] + Math.sin(turn) * long * k]];

export function photosynthesis(s: MoreOf<'photosynthesis'>): Sheet {
  const sheet = new Sheet();
  const pen = onto(sheet);
  const [sun, ground]: [At, number] = [[-250, -190], 120];
  const leaves: readonly (readonly [At, number, number, number])[] = [[[0, 40], Math.PI + 0.42, 124, 58], [[2, 12], -0.42, 132, 62], [[-2, -34], Math.PI + 0.56, 118, 54], [[2, -62], -0.62, 112, 52], [[0, -96], -1.62, 92, 44]];
  const lit = meant(s.mark, ['Light', 'Carbon dioxide', 'Water', 'Oxygen', 'Sugar'], 'Light');
  const tone = (n: string, other: Tone = 'ink'): Tone => (n === lit ? 'sea' : other);
  sheet.part(() => {
    stamp(pen, round(32, 0.95, 7.4), ...sun, tone('Light'));
    sheet.live([sun[0] - 66, sun[1] - 66, sun[0] + 66, sun[1] + 66], (t, put) => { for (let i = 0; i < 16; i++) { const a = (i / 16) * TAU + t * 0.06; const far = i % 2 === 0 ? 3 : 2; for (let j = 0; j < far; j++) put(sun[0] + (43 + j * 8) * Math.cos(a), sun[1] + (43 + j * 8) * Math.sin(a), 0.8 - j * 0.16, tone('Light')); } });
    sheet.text(sun[0] + 84, sun[1] + 2, 'Light', { size: 17, weight: 670, anchor: 'start' });
  });
  sheet.part(() => {
    sheet.field([-300, ground + 4, 300, ground + 116], (x, y) => 0.44 * Math.max(0, 1 - (y - ground) / 120) * clamp((300 - Math.abs(x)) / 90), 'soft');
    sheet.row([[-300, ground], [300, ground]], { size: 0.6, tone: 'soft' });
  });
  const roots = ([[1.5, 40], [0.7, 34], [2.42, 34]] as const).flatMap(([a, long], i) => branches([0, ground + 4], a, long, 3, 0.45, 0.76, i + 4));
  sheet.part(() => { for (const { line, level } of roots) sheet.row(line, { size: 0.86 - level * 0.18, every: 6.6 }); });
  sheet.part(() => { for (const d of [-4, 4]) sheet.row(curve([[d, ground], [d * 1.1, 40], [d * 0.8, -40], [d * 0.4, -96]]), { size: 0.86, every: 7 }); });
  leaves.forEach(([at, a, long, wide]) => sheet.part(() => {
    const line = leafLine(at, a, long, wide);
    body(sheet, blob(line), [at[0] - 140, at[1] - 110, at[0] + 144, at[1] + 40], { rim: 0.9, every: 7.4, fill: (d) => 0.34 + 0.3 * clamp(1 - d / 20) });
    sheet.row(vein(at, a, long), { size: 0.86, every: 7 });
  }));
  const hits = leaves.slice(0, 5).map(([at, a, long]): At => [at[0] + Math.cos(a) * long * 0.55, at[1] + Math.sin(a) * long * 0.55]);
  // Each goes its own way: light and gas to the leaves, water up, sugar down.
  sheet.part(() => sheet.live([-330, -196, 300, 60], (t, put) => {
    [2, 0, 4].forEach((n, i) => { const from: At = [sun[0] + 48 + i * 10, sun[1] + 58 - i * 14]; const to = hits[n]; const long = Math.hypot(to[0] - from[0], to[1] - from[1]); for (let j = 0; j < long / 4.6; j++) { const q = (j * 4.6) / long; const w = 5 * Math.sin((q * long) / 8 - t * 5); const [x, y] = mix(from, to, q); put(x + (w * (from[1] - to[1])) / long, y + (w * (to[0] - from[0])) / long, 0.56 * during(q, 0, 0.1) * (1 - during(q, 0.9, 1)), tone('Light')); } });
  }));
  sheet.part(() => {
    sheet.text(-250, 74, 'Carbon dioxide', { size: 16, weight: 640 }); if (s.labels) note(sheet, -250, 95, 'from the air');
    sheet.live([-320, -90, 0, 90], (t, put) => { for (let i = 0; i < 6; i++) { const k = (t * 0.13 + i / 6) % 1; const [x, y] = mix([-306 + (i % 3) * 26, 38 - (i % 2) * 22], [hits[0][0] - 8, hits[0][1] + 6], smooth(k)); const show = during(k, 0, 0.12) * (1 - during(k, 0.86, 1)); const [dx, dy] = drift(i, t, 4); for (const [a, size] of [[-8, 1], [0, 1.4], [8, 1]] as const) put(x + dx + a, y + dy + a * 0.3, size * show, tone('Carbon dioxide')); } });
  });
  sheet.part(() => {
    sheet.text(252, -84, 'Oxygen', { size: 16, weight: 640 }); if (s.labels) note(sheet, 252, -63, 'for us to breathe');
    sheet.live([30, -196, 300, 20], (t, put) => { for (let i = 0; i < 7; i++) { const k = (t * 0.13 + i / 7) % 1; const from = hits[i % 2 === 0 ? 1 : 3]; const [x, y] = mix([from[0], from[1] - 14], [200 + 60 * noise(i, 1), -176 + 30 * noise(i, 2)], smooth(k)); const show = during(k, 0, 0.12) * (1 - during(k, 0.82, 1)); const [dx, dy] = drift(i + 7, t, 4); for (const a of [-4, 4]) put(x + dx + a, y + dy, 1.25 * show, tone('Oxygen')); } });
  });
  const up = along([[24, ground + 70], [8, ground + 30], [0, ground], [0, 0], [0, -92]]);
  sheet.part(() => {
    sheet.text(76, ground + 58, 'Water', { size: 16, weight: 640, anchor: 'start' }); if (s.labels) sheet.text(76, ground + 78, 'from the soil', { size: 13, tone: 'soft', anchor: 'start' });
    sheet.live([-20, -100, 90, ground + 90], (t, put) => { for (let i = 0; i < 11; i++) { const k = (t * 0.1 + i / 11) % 1; const [x, y] = up(k); put(x - 1.5, y, 1.35 * during(k, 0, 0.06) * (1 - during(k, 0.9, 1)), tone('Water')); } });
  });
  sheet.part(() => {
    sheet.text(200, 60, 'Sugar', { size: 16, weight: 640, anchor: 'start' }); if (s.labels) sheet.text(200, 80, 'food for the whole plant', { size: 13, tone: 'soft', anchor: 'start' });
    const way = along([hits[1], [10, 8], [8, 60], [8, ground], [-4, ground + 40]]);
    const six = ring(0, 0, 8.4, 8.4, 0, 0, TAU, 6).slice(0, 6);
    sheet.live([-30, -60, 190, ground + 60], (t, put) => { for (let i = 0; i < 4; i++) { const k = (t * 0.07 + i / 4 + 0.08) % 1; const [x, y] = way(k); for (const [a, b] of six) put(x + a, y + b, 0.82 * during(k, 0, 0.08) * (1 - during(k, 0.92, 1)), tone('Sugar')); } });
    sheet.row([[192, 58], [hits[1][0] + 30, hits[1][1] + 22]], { size: 0.32, tone: 'soft', every: 7 });
  });
  sheet.part(() => sheet.text(0, ground + 146, '6 CO2 + 6 H2O + light → C6H12O6 + 6 O2', { size: 18, weight: 650, chem: true }));
  return sheet;
}

export function leaf(s: MoreOf<'leaf'>): Sheet {
  const sheet = new Sheet();
  const pen = onto(sheet);
  const [W, open]: [number, At] = [206, [84, 268]];
  const names: Named[] = [
    { name: 'Waxy layer', at: [-190, -2], side: 'left', more: 'keeps water in' }, { name: 'Upper skin', at: [-186, 18], side: 'left' }, { name: 'Palisade cells', at: [-186, 84], side: 'left', more: 'full of chloroplasts, most sugar is made here' }, { name: 'Lower skin', at: [-186, 266], side: 'left' },
    { name: 'Vein', at: [70, 176], side: 'right', more: 'brings water, takes sugar away' }, { name: 'Spongy cells', at: [186, 200], side: 'right', more: 'with room for air' }, { name: 'Stoma', at: [104, 266], side: 'right', more: 'a mouth that opens and shuts' },
  ];
  const { tag, tone } = tags(sheet, s, names, { left: -222, right: 222, top: 4, bottom: 262, wide: 122 }, 'Stoma');
  const wall = (cx: number, cy: number, w: number, h: number, r: number, size: number, t: Tone) => { const line = curve(ring(cx, cy, w / 2, h / 2, 0, 0, TAU, 24).slice(0, 24).map(([x, y]): At => { const f = (v: number, half: number) => Math.sign(v) * Math.min(half, Math.abs(v) * (1 + 0.4 * (1 - r))); return [cx + f(x - cx, w / 2), cy + f(y - cy, h / 2)]; }), true, 3); stamp(pen, beads(line, size, 6.6), 0, 0, t); };
  sheet.part(() => { sheet.row([[-W, -4], [W, -4]], { size: 0.95, every: 6.6, tone: tone('Waxy layer') }); tag('Waxy layer'); });
  sheet.part(() => { for (let i = 0; i < 9; i++) wall(-W + 23 + i * 45.8, 18, 42, 24, 0.1, 0.62, tone('Upper skin')); tag('Upper skin'); });
  sheet.part(() => { for (let i = 0; i < 14; i++) wall(-W + 15 + i * 29.4, 84, 26, 92, 0.25, 0.62, tone('Palisade cells')); tag('Palisade cells'); });
  const inside: readonly (readonly [At, number, number])[] = Array.from({ length: 14 }, (_, i) => [[-W + 15 + i * 29.4, 84], 7, 38] as const);
  const loose: readonly (readonly [number, number, number])[] = [[-182, 156, 21], [-138, 162, 20], [-92, 152, 17], [-166, 204, 19], [-118, 208, 21], [-70, 200, 17], [-180, 238, 13], [-30, 232, 14], [110, 158, 19], [154, 152, 20], [188, 172, 17], [128, 204, 17], [172, 212, 20], [146, 238, 11], [22, 234, 12]];
  sheet.part(() => { for (const [x, y, r] of loose) stamp(pen, beads(ring(x, y, r, r * 0.92), 0.62, 6.4), 0, 0, tone('Spongy cells')); tag('Spongy cells'); });
  // The green grains wander along the walls of their cells.
  sheet.part(() => sheet.live([-W, 40, W, 250], (t, put) => {
    inside.forEach(([[cx, cy], rx, ry], i) => { for (let j = 0; j < 7; j++) { const a = (j / 7) * TAU + t * 0.12 + i; put(cx + (rx - 1.5) * Math.cos(a), cy + ry * Math.sin(a), 1.15, 'ink'); } });
    loose.forEach(([x, y, r], i) => { for (let j = 0; j < 3; j++) { const a = (j / 3) * TAU + t * 0.1 + i * 2; put(x + (r - 9) * Math.cos(a), y + (r - 9) * Math.sin(a), 1.3, 'ink'); } });
  }));
  sheet.part(() => {
    const at: At = [22, 174];
    stamp(pen, beads(ring(...at, 50, 40), 0.72, 6.8), 0, 0, tone('Vein'));
    for (const [x, y, r] of [[-20, -16, 9], [2, -20, 10], [23, -14, 9], [-9, 0, 7], [12, 1, 7]] as const) stamp(pen, beads(ring(at[0] + x, at[1] + y, r), 0.8, 5.6), 0, 0, tone('Vein'));
    for (let i = 0; i < 13; i++) stamp(pen, round(2.6, 0.7, 2.6), at[0] - 26 + (i % 7) * 8.6 + (i > 6 ? 4 : 0), at[1] + 16 + (i > 6 ? 9 : 0), tone('Vein'));
    tag('Vein');
  });
  sheet.part(() => { for (let i = 0; i < 9; i++) { const x = -W + 23 + i * 45.8; if (Math.abs(x - open[0]) > 40) wall(x, 268, 42, 22, 0.1, 0.62, tone('Lower skin')); } wall(open[0] - 46, 268, 26, 20, 0.1, 0.6, tone('Lower skin')); wall(open[0] + 46, 268, 24, 20, 0.1, 0.6, tone('Lower skin')); tag('Lower skin'); });
  sheet.part(() => {
    sheet.live([open[0] - 34, 246, open[0] + 34, 292], (t, put) => {
      const gap = 7 + 6 * (0.5 + 0.5 * Math.sin(t * 0.7));
      for (const side of [-1, 1]) { stamp(put, beads(ring(0, 0, 10, 14), 1, 6), open[0] + side * (gap + 10), 268, tone('Stoma'), side * 0.24); put(open[0] + side * (gap + 10), 268, 1.3, tone('Stoma')); }
    });
    tag('Stoma');
  });
  sheet.part(() => {
    sheet.live([20, 210, 160, 332], (t, put) => {
      for (let i = 0; i < 5; i++) { const k = (t * 0.15 + i / 5) % 1; const [x, y] = mix([open[0] - 40, 326], [open[0] + 8, 222], k); const q = Math.sin(k * Math.PI) ** 0.5; const px = mix([x, 0], [open[0], 0], 1 - Math.abs(y - 268) / 58)[0]; for (const [a, size] of [[-6.4, 0.7], [0, 1], [6.4, 0.7]] as const) put(px + a * 0.4, y + a, size * q, 'ink'); }
      for (let i = 0; i < 5; i++) { const k = (t * 0.15 + i / 5 + 0.1) % 1; const y = 222 + 104 * k; const px = open[0] + 44 * Math.max(0, (k - 0.45) / 0.55); for (const a of [-3.6, 3.6]) put(px + a, y, 0.95 * Math.sin(k * Math.PI) ** 0.5, 'sea'); }
    });
    if (s.labels) { sheet.text(open[0] - 56, 330, 'Carbon dioxide in', { size: 14, weight: 620, anchor: 'end' }); sheet.text(open[0] + 62, 330, 'Oxygen and water out', { size: 14, weight: 620, anchor: 'start' }); }
  });
  return sheet;
}

export function flower(s: MoreOf<'flower'>): Sheet {
  const sheet = new Sheet();
  const pen = onto(sheet);
  const box: Box = [-220, -190, 220, 200];
  const names: Named[] = [
    { name: 'Petal', at: [-190, -112], side: 'left', more: 'calls insects' }, { name: 'Anther', at: [-70, -82], side: 'left', more: 'makes pollen' }, { name: 'Filament', at: [-52, -20], side: 'left' }, { name: 'Sepal', at: [-64, 88], side: 'left', more: 'kept the bud safe' },
    { name: 'Stigma', at: [12, -112], side: 'right', more: 'pollen sticks here' }, { name: 'Style', at: [6, -48], side: 'right' }, { name: 'Ovary', at: [27, 48], side: 'right', more: 'becomes the fruit' }, { name: 'Ovule', at: [10, 32], side: 'right', more: 'becomes a seed' },
  ];
  const { tag, tone } = tags(sheet, s, names, { left: -226, right: 226, top: -112, bottom: 112, wide: 110 }, 'Ovule');
  const petal = (side: number, back: boolean): At[] => (back ? curve([[side * 14, 62], [side * 62, 10], [side * 92, -70], [side * 80, -150], [side * 40, -178], [side * 14, -140]]) : curve([[side * 18, 72], [side * 84, 58], [side * 160, 8], [side * 206, -70], [side * 196, -130], [side * 150, -128], [side * 104, -74], [side * 60, 10], [side * 22, 58]], true));
  sheet.part(() => { for (const side of [-1, 1]) { body(sheet, blob(petal(side, false)), box, { rim: 0.9, every: 7.6, fill: (d, _, y) => 0.26 + 0.42 * clamp((-y + 60) / 190) * clamp(1 - d / 46), tone: tone('Petal') }); sheet.row(petal(side, true), { size: 0.46, tone: tone('Petal', 'soft') }); } tag('Petal'); });
  sheet.part(() => { for (const side of [-1, 1]) body(sheet, blob(curve([[side * 14, 80], [side * 44, 78], [side * 88, 90], [side * 104, 112], [side * 62, 108], [side * 20, 98]], true)), box, { rim: 0.8, fill: 0.62, tone: tone('Sepal') }); tag('Sepal'); });
  sheet.part(() => { body(sheet, melt(10, oval(0, 88, 22, 15), tube([[0, 90], [0, 196]], 7)), [-40, 60, 40, 190], { rim: 0.86, fill: 0.4 }); });
  const stems: readonly (readonly At[])[] = [[[-18, 70], [-40, 10], [-60, -74]], [[18, 70], [40, 10], [60, -74]], [[-12, 70], [-24, 10], [-32, -58]], [[12, 70], [24, 10], [32, -58]]];
  sheet.part(() => { for (const l of stems) sheet.row(curve(l), { size: 0.62, every: 6.6, tone: tone('Filament') }); tag('Filament'); });
  sheet.part(() => { stems.forEach((l, i) => { const [x, y] = l[2]; stamp(pen, [...beads(ring(0, 0, 9, 16), 0.86, 6), ...round(3, 0.9, 3).map(([a, b, c]) => [a, b * 2.4, c] as const)], x, y - 14, tone('Anther'), (i % 2 === 0 ? -1 : 1) * 0.22); }); tag('Anther'); });
  const pistil = melt(12, oval(0, 42, 27, 34), tube([[0, 20], [0, -98]], 6.4), oval(0, -104, 17, 9));
  sheet.part(() => { body(sheet, pistil, [-40, -124, 40, 84], { rim: 0.92, every: 7, tone: tone('Ovary') }); tag('Ovary'); });
  sheet.part(() => { for (const x of [-12, -6, 0, 6, 12]) sheet.dot(x, -113 - (x % 12 === 0 ? 0 : 3), 0.95, tone('Stigma')); tag('Stigma'); });
  sheet.part(() => tag('Style'));
  sheet.part(() => { for (const [x, y] of [[-10, 32], [10, 32], [-10, 54], [10, 54]]) stamp(pen, round(6.6, 0.95, 5.4), x, y, tone('Ovule')); tag('Ovule'); });
  // Pollen flies over, sticks, and grows a tube down to an ovule.
  const down = along(curve([[-2, -112], [1, -60], [0, 0], [4, 18], [9, 28]]));
  sheet.part(() => sheet.live([-150, -200, 80, 60], (t, put) => {
    const k = ((t + 4.2) % 9) / 9;
    const [x, y] = mix([-140, -186], [-2, -121], during(k, 0, 0.3));
    const show = during(k, 0, 0.05) * (1 - during(k, 0.94, 1));
    stamp(put, round(5.6, 1.05, 5), x, y - 26 * Math.sin(Math.PI * during(k, 0, 0.3)), 'sea', 0, 1, show);
    for (let i = 0; i < 26; i++) { const q = i / 26; if (q < during(k, 0.34, 0.86)) put(...down(q), 0.95 * show, 'sea'); }
    for (let i = 0; i < 10; i++) { const q = (t * 0.12 + i / 10) % 1; const from = stems[i % 2 === 0 ? 0 : 2][2]; const [dx, dy] = drift(i, t, 6); put(from[0] - 18 * q + dx, from[1] - 30 - 40 * q + dy, 0.95 * Math.sin(q * Math.PI), 'ink'); }
  }));
  return sheet;
}
