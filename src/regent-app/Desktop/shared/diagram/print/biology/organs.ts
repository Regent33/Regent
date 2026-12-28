// Organs at work: lungs that breathe, food on its way through the body, and
// the small filter that the kidneys are full of.
import type { MoreOf } from '../../kinds';
import { type At, Sheet, type Tone } from '../press';
import { along, beads, blob, body, type Box, branches, curve, drift, during, edge, melt, mix, noise, onto, oval, ring, round, smooth, stamp, TAU, tube } from './shapes';
import { type Named, note, tags } from './tags';

export function lungs(s: MoreOf<'lungs'>): Sheet {
  const sheet = new Sheet();
  const box: Box = [-190, -176, 190, 130];
  const right = curve([[-60, -152], [-104, -118], [-140, -44], [-156, 40], [-160, 92], [-112, 72], [-62, 66], [-28, 78], [-30, 10], [-34, -60], [-36, -128]], true);
  const left = curve([[60, -152], [104, -118], [140, -44], [156, 40], [160, 92], [118, 74], [80, 70], [60, 74], [62, 40], [40, 14], [34, -60], [36, -128]], true);
  const fits = melt(1, blob(right), blob(left));
  const { tag, tone } = tags(sheet, s, [
    { name: 'Windpipe', at: [-10, -184], side: 'left' }, { name: 'Lung', at: [-126, -76], side: 'left' }, { name: 'Bronchus', at: [-24, -58], side: 'left', more: 'splits again and again' }, { name: 'Diaphragm', at: [-146, 112], side: 'left', more: 'pulls down to breathe in' },
  ], { left: -184, right: 190, top: -184, bottom: 112, wide: 104 }, 'Bronchus');
  // The pipes: every branch splits in two until it would leave the lung.
  const pipes = ([-1, 1] as const).flatMap((side) => ([[-1.18, 40], [-0.05, 46], [0.98, 54]] as const).flatMap(([a, long], i) => branches([side * 44, -46 + i * 6], side < 0 ? Math.PI - a : a, long, 4, 0.5, 0.76, i * 3 + side, (x, y) => fits(x, y) < -13).map((b) => ({ ...b, way: [[0, -196], [0, -92], [side * 4, -84], ...b.way] as At[] }))));
  const breath = (t: number) => { const k = ((t + 0.5) % 4.8) / 4.8; return smooth(k / 0.42) * (1 - smooth((k - 0.46) / 0.5)); };
  sheet.part(() => {
    sheet.live([-190, -170, 190, 130], (t, put) => { const b = breath(t); for (const [line, side] of [[right, -1], [left, 1]] as const) for (const [x, y] of beads(line, 1, 7.4)) put(side * 30 + (x - side * 30) * (1 + 0.07 * b), y + 0.1 * b * Math.max(0, y + 60) - 3 * b * during(y, -60, -150), 0.86, tone('Lung')); });
    body(sheet, fits, box, { rim: 0, fill: 0.2, pad: 13, tone: tone('Lung', 'soft') });
    tag('Lung');
  });
  sheet.part(() => {
    for (let y = -196; y <= -88; y += 9) { sheet.dot(-9, y, 0.8, tone('Windpipe')); sheet.dot(9, y, 0.8, tone('Windpipe')); if (y % 2 === 0) for (const x of [-3, 3]) sheet.dot(x, y, 0.4, tone('Windpipe', 'soft')); }
    tag('Windpipe');
  });
  sheet.part(() => { for (const x of [-1, 1]) sheet.row([[x * 5, -86], [x * 44, -46], [x * 45, -34]], { size: 1, tone: tone('Bronchus') }); for (const { line, level } of pipes) sheet.row(line, { size: 0.8 - level * 0.13, every: 6.6, tone: tone('Bronchus') }); tag('Bronchus'); });
  sheet.part(() => {
    sheet.live([-184, 72, 184, 142], (t, put) => { const b = breath(t); for (let x = -176; x <= 176; x += 7.4) { const dome = 118 - (1 - 0.55 * b) * (26 * Math.exp(-(((Math.abs(x) - 86) / 66) ** 2)) + 8); put(x, dome, 1, tone('Diaphragm')); } });
    tag('Diaphragm');
  });
  const ways = pipes.filter((b) => b.last).filter((_, i, all) => i % Math.ceil(all.length / 22) === 0).map((b) => along(b.way));
  sheet.part(() => sheet.live([-160, -200, 160, 120], (t, put) => {
    // In with oxygen, out with carbon dioxide.
    const k = ((t + 0.5) % 4.8) / 4.8;
    const into = k < 0.44;
    ways.forEach((w, i) => { for (let j = 0; j < 3; j++) { const q = (into ? k / 0.44 : 1 - (k - 0.46) / 0.54) * 1.35 - j * 0.13 - 0.05 * noise(i, j); if (q <= 0 || q >= 1) continue; const [x, y] = w(q); put(x, y, 1.25, into ? 'sea' : 'ink'); } });
  }));
  // One air sac from close by, with a fine vessel around it.
  const [cx, cy, r] = [304, -18, 58];
  sheet.part(() => { sheet.dot(118, 22, 1.5); sheet.row([[126, 18], [cx - r - 34, cy - 14]], { size: 0.32, tone: 'soft', every: 7 }); });
  sheet.part(() => {
    const sac = melt(3, oval(cx, cy, 40), ...Array.from({ length: 7 }, (_, i) => oval(cx + 41 * Math.cos(i * 0.86 - 1.02), cy + 41 * Math.sin(i * 0.86 - 1.02), 17)), tube([[cx - 6, cy - 20], [cx - 16, cy - 92]], 9));
    body(sheet, sac, [cx - 80, cy - 90, cx + 80, cy + 80], { rim: 0.8, every: 6.4 });
    const loop = ring(cx, cy, r + 17, r + 17, 0, Math.PI * 1.02, -0.32, 60);
    const at = along(loop);
    for (const d of [-1, 1]) for (let i = 0; i <= 40; i++) { const [x, y] = at(i / 40); const far = 1 + (d * 9) / (r + 17); sheet.dot(cx + (x - cx) * far, cy + (y - cy) * far, 0.56, i < 20 ? 'ink' : 'sea'); }
    sheet.live([cx - 90, cy - 96, cx + 90, cy + 90], (t, put) => {
      for (let i = 0; i < 26; i++) { const k = (i / 26 + t * 0.07) % 1; const [x, y] = at(k); put(x + (noise(i, 3) - 0.5) * 7, y + (noise(i, 4) - 0.5) * 7, 1.2, k < 0.5 ? 'ink' : 'sea'); }
      for (let i = 0; i < 12; i++) { const a = 0.35 + (i / 12) * 2.6; const k = (t * 0.26 + noise(i, 7)) % 1; const far = i % 2 === 0 ? 14 + 56 * k : 70 - 56 * k; put(cx + far * Math.cos(a), cy + far * Math.sin(a), 1.15 * during(k, 0, 0.15) * (1 - during(k, 0.85, 1)), i % 2 === 0 ? 'sea' : 'ink'); }
    });
    sheet.text(cx, cy + 112, 'Air sac', { size: 17, weight: 660 });
    if (s.labels) note(sheet, cx, cy + 134, 'oxygen goes into the blood, carbon dioxide comes out', 176);
  });
  return sheet;
}

export function digestion(s: MoreOf<'digestion'>): Sheet {
  const sheet = new Sheet();
  const box: Box = [-130, -260, 130, 220];
  const stomach = blob(curve([[4, -58], [18, -84], [50, -92], [78, -66], [76, -24], [46, 4], [6, 10], [-14, -2], [12, -16], [30, -34]], true));
  const liver = blob(curve([[-98, -50], [-84, -86], [-40, -102], [8, -98], [0, -76], [-14, -52], [-46, -22], [-84, -6], [-98, -18]], true));
  const large = curve([[-70, 152], [-78, 112], [-78, 60], [-66, 42], [-30, 44], [0, 52], [34, 44], [68, 34], [82, 50], [84, 104], [80, 140], [58, 158], [34, 152], [12, 160], [4, 184], [4, 206]]);
  const coil: At[] = [[-18, 4], [-40, 12], [-44, 34], [-20, 40], [6, 34], [34, 62], [52, 74], [10, 78], [-46, 72], [-52, 90], [0, 94], [54, 92], [52, 110], [0, 112], [-46, 110], [-44, 128], [6, 130], [44, 126], [30, 142], [-20, 144], [-58, 148]];
  const gut = curve(coil);
  const names: Named[] = [
    { name: 'Mouth', at: [-6, -214], side: 'left', more: 'chews and wets' }, { name: 'Liver', at: [-84, -58], side: 'left', more: 'makes bile' }, { name: 'Gallbladder', at: [-43, 3], side: 'left' }, { name: 'Large intestine', at: [-86, 84], side: 'left', more: 'takes water back, a day or two' }, { name: 'Appendix', at: [-72, 176], side: 'left' },
    { name: 'Oesophagus', at: [7, -132], side: 'right' }, { name: 'Stomach', at: [68, -52], side: 'right', more: 'mashes it, 2 to 5 hours' }, { name: 'Pancreas', at: [62, 18], side: 'right', more: 'makes juices' }, { name: 'Small intestine', at: [54, 82], side: 'right', more: 'takes the food in, 2 to 6 hours' }, { name: 'Rectum', at: [12, 190], side: 'right' },
  ];
  const { tag, tone } = tags(sheet, s, names, { left: -152, right: 152, top: -214, bottom: 180, wide: 128 }, 'Small intestine');
  // The body around it, only hinted at.
  sheet.part(() => {
    sheet.row(ring(0, -218, 33, 40), { size: 0.5, tone: 'soft' });
    for (const side of [-1, 1]) sheet.row(curve([[side * 17, -182], [side * 20, -164], [side * 62, -148], [side * 108, -130], [side * 118, -92]]), { size: 0.5, tone: 'soft' });
    for (const side of [-1, 1]) sheet.row(curve([[side * 104, -92], [side * 108, -20], [side * 100, 60], [side * 112, 140], [side * 118, 212]]), { size: 0.5, tone: 'soft' });
  });
  sheet.part(() => { sheet.row(curve([[-13, -205], [-6, -201], [6, -201], [13, -205]]), { size: 0.9, every: 6, tone: tone('Mouth') }); sheet.row(curve([[-13, -205], [-5, -209], [0, -207], [5, -209], [13, -205]]), { size: 0.7, every: 6, tone: tone('Mouth') }); tag('Mouth'); });
  sheet.part(() => { for (const d of [-6, 6]) sheet.row(curve([[d, -192], [d, -130], [d + 4, -84], [d + 8, -70]]), { size: 0.7, tone: tone('Oesophagus') }); tag('Oesophagus'); });
  sheet.part(() => { body(sheet, liver, box, { rim: 0.72, fill: 0.62, tone: tone('Liver') }); tag('Liver'); });
  sheet.part(() => { stamp(onto(sheet), round(8, 0.9, 5.4), -36, -4, tone('Gallbladder')); tag('Gallbladder'); });
  sheet.part(() => { body(sheet, stomach, box, { rim: 0.95, every: 7.6, fill: 0.3, tone: tone('Stomach') }); tag('Stomach'); });
  sheet.part(() => { body(sheet, tube(curve([[-24, 26], [10, 24], [42, 18], [70, 6]]), (k) => 9 - 4 * k), box, { rim: 0.6, fill: 0.5, pad: 3, pitch: 6, tone: tone('Pancreas') }); tag('Pancreas'); });
  const bumpy = tube(large, (k) => 11.5 + 2.4 * Math.sin(k * 88));
  sheet.part(() => { body(sheet, bumpy, box, { rim: 0.78, tone: tone('Large intestine') }); tag('Large intestine'); });
  sheet.part(() => { stamp(onto(sheet), beads(curve([[-72, 166], [-74, 176], [-66, 182]]), 0.9, 6), 0, 0, tone('Appendix')); tag('Appendix'); });
  sheet.part(() => { sheet.row(gut, { size: 1.3, every: 8, tone: tone('Small intestine') }); tag('Small intestine'); });
  sheet.part(() => { sheet.dot(4, 206, 0.9, tone('Rectum')); tag('Rectum'); });
  // Food goes down in waves, one swallow after the other.
  const at = along([...curve([[0, -200], [0, -130], [6, -72], [44, -62], [50, -26], [14, -2]]), ...gut, ...large]);
  sheet.part(() => sheet.live(box, (t, put) => { for (let i = 0; i < 9; i++) for (let j = 0; j < 4; j++) { const k = (i / 9 + t * 0.018 - j * 0.0045 + 2) % 1; const [x, y] = at(k); const [dx, dy] = drift(i * 4 + j, t, 1.4); put(x + dx, y + dy, ((k > 0.2 && k < 0.62 ? 0.75 : 1.55) - j * 0.14) * during(k, 0, 0.01) * (1 - during(k, 0.99, 1)), k > 0.2 && k < 0.62 ? 'paper' : 'sea'); } }));
  return sheet;
}

export function nephron(s: MoreOf<'nephron'>): Sheet {
  const sheet = new Sheet();
  const box: Box = [-270, -190, 230, 200];
  const [gx, gy] = [-92, -108];
  const first: At[] = [[gx + 34, gy], [-36, -112], [-18, -136], [4, -110], [-10, -84], [16, -70], [34, -96]];
  const loop: At[] = [[42, -60], [42, 10], [42, 100], [48, 140], [60, 150], [72, 140], [78, 100], [78, 10], [78, -60]];
  const last: At[] = [[88, -96], [108, -128], [128, -104], [112, -78], [138, -64], [160, -84], [172, -96]];
  const pipe = curve([...first, ...loop, ...last]);
  const duct: At[] = [[186, -128], [186, 0], [186, 186]];
  const names: Named[] = [
    { name: 'Glomerulus', at: [gx - 12, gy - 8], side: 'left', more: 'a knot of fine vessels: filters the blood' }, { name: 'Capsule', at: [gx - 20, gy + 32], side: 'left', more: 'catches what comes out' },
    { name: 'First tubule', at: [6, -124], side: 'right', more: 'takes sugar and most water back' }, { name: 'Second tubule', at: [128, -114], side: 'right' }, { name: 'Loop of Henle', at: [84, 74], side: 'right', more: 'saves water' }, { name: 'Collecting duct', at: [194, 128], side: 'right', more: 'to the bladder' },
  ];
  const { tag, tone } = tags(sheet, s, names, { left: -184, right: 226, top: -150, bottom: 150, wide: 124 }, 'Glomerulus');
  sheet.part(() => { sheet.row([[-60, -34], [206, -34]], { size: 0.36, tone: 'soft', every: 9 }); sheet.text(-60, -48, 'Cortex', { size: 13, tone: 'soft', anchor: 'start' }); sheet.text(-60, -20, 'Medulla', { size: 13, tone: 'soft', anchor: 'start' }); });
  sheet.part(() => { for (const l of edge(tube(curve([...first.slice(1), loop[0]]), 9), box)) sheet.row(l, { size: 0.62, tone: tone('First tubule') }); tag('First tubule'); });
  sheet.part(() => { for (const l of edge(tube(curve(loop), 8), box)) sheet.row(l, { size: 0.62, tone: tone('Loop of Henle') }); tag('Loop of Henle'); });
  sheet.part(() => { for (const l of edge(tube(curve([loop[loop.length - 1], ...last]), 9), box)) sheet.row(l, { size: 0.62, tone: tone('Second tubule') }); tag('Second tubule'); });
  sheet.part(() => { for (const l of edge(tube(duct, 12), [box[0], box[1], box[2], 186])) sheet.row(l, { size: 0.86, tone: tone('Collecting duct') }); tag('Collecting duct'); });
  sheet.part(() => { sheet.row(ring(gx, gy, 38, 38, 0, 0.3, TAU - 0.3), { size: 0.86, tone: tone('Capsule') }); sheet.row(ring(gx, gy, 46, 46, 0, 0.28, TAU - 0.28), { size: 0.5, tone: tone('Capsule') }); tag('Capsule'); });
  const knot = curve([[gx - 74, gy - 40], [gx - 44, gy - 22], [gx - 18, gy - 24], [gx + 4, gy - 26], [gx + 22, gy - 10], [gx + 4, gy + 4], [gx - 22, gy - 6], [gx - 20, gy + 14], [gx + 4, gy + 24], [gx + 22, gy + 10], [gx + 4, gy - 12], [gx - 10, gy + 2], [gx - 24, gy + 10], [gx - 46, gy + 8], [gx - 78, gy + 26]]);
  sheet.part(() => { sheet.row(knot, { size: 1.05, every: 7, tone: tone('Glomerulus'), flow: true }); tag('Glomerulus'); });
  // Much is filtered out; nearly all of it leaves the pipe again and goes back.
  const at = along([[gx + 26, gy], ...pipe, ...duct.slice(0, 1), ...duct]);
  sheet.part(() => {
    sheet.live(box, (t, put) => { for (let i = 0; i < 110; i++) {
      const k = (noise(i, 1) + t * 0.035) % 1;
      const leave = i < 14 ? 2 : 0.08 + 0.72 * noise(i, 2) ** 1.6;
      const [x, y] = at(Math.min(k, leave));
      if (k <= leave) { put(x + (noise(i, 3) - 0.5) * 8, y + (noise(i, 4) - 0.5) * 8, 0.95 * during(k, 0, 0.02) * (1 - during(k, 0.985, 1)), 'sea'); continue; }
      const out = (k - leave) / 0.06;
      if (out < 1) { const [ux, uy] = mix([0, 0], [Math.cos(noise(i, 5) * TAU), Math.sin(noise(i, 5) * TAU)], 26 * out); put(x + ux, y + uy, 0.95 * (1 - out), 'sea'); }
    } });
    if (s.labels) sheet.text(0, 224, 'Of 180 litres filtered a day, about 1.5 leave as urine', { size: 16, weight: 640 });
  });
  // Where it sits: a tiny part of the kidney.
  sheet.part(() => {
    const [kx, ky] = [-206, 96];
    const bean = curve([[kx - 8, ky - 74], [kx - 44, ky - 48], [kx - 54, ky + 4], [kx - 40, ky + 54], [kx - 4, ky + 76], [kx + 26, ky + 54], [kx + 22, ky + 20], [kx + 8, ky + 2], [kx + 22, ky - 20], [kx + 26, ky - 56]], true);
    body(sheet, blob(bean), [kx - 64, ky - 84, kx + 44, ky + 84], { rim: 0.86, fill: (d) => 0.24 + 0.4 * Math.max(0, 1 - d / 26) });
    for (const d of [-5, 5]) sheet.row(curve([[kx + 12, ky + 4 + d], [kx + 34, ky + 14 + d], [kx + 44 + d, ky + 52], [kx + 44 + d, ky + 90]]), { size: 0.6, tone: 'ink' as Tone });
    sheet.row([[kx - 28, ky - 48], [-150, -64]], { size: 0.32, tone: 'soft', every: 7 });
    sheet.dot(kx - 30, ky - 44, 1.5, 'sea');
    sheet.text(kx + 76, ky - 6, 'Kidney', { size: 16, weight: 650, anchor: 'start' });
    if (s.labels) note(sheet, kx + 76, ky + 15, 'a million of them in each', 110, { anchor: 'start' });
  });
  return sheet;
}
