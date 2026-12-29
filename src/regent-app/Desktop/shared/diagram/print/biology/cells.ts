// Whole living things under the microscope: a cell of an animal or a plant, a
// bacterium, and a virus on its way in.
import type { MoreOf } from '../../kinds';
import { outside } from '../lines';
import { type At, type Pen, Sheet } from '../press';
import { along, beads, blob, body, type Box, curve, cut, drift, during, type Far, noise, onto, oval, ring, round, stamp, TAU } from './shapes';
import { type Named, tags } from './tags';

const POWER = [...beads(ring(0, 0, 32, 15), 0.62, 6.4), ...beads([[-22, 4], [-16, -7], [-9, 7], [-2, -8], [5, 7], [12, -7], [19, 5]], 0.42, 5)];
const GREEN = [...beads(ring(0, 0, 27, 15), 0.62, 6.4), ...[-14, -5, 5, 14].flatMap((x) => [-6, 0, 6].map((y) => [x, y, 0.78] as const))];

export function livingcell(s: MoreOf<'livingcell'>): Sheet {
  const sheet = new Sheet();
  const pen = onto(sheet);
  const plant = s.kind === 'plant';
  const skin: Far = plant ? (x, y) => outside(x, y, 0, 0, 408, 340, 44) : blob(curve([[-206, -30], [-172, -118], [-78, -162], [30, -156], [128, -142], [204, -72], [212, 24], [166, 112], [72, 160], [-34, 154], [-136, 138], [-200, 66]], true));
  const all: Box = [-216, -180, 220, 180];
  const core: At = plant ? [-112, -62] : [-34, -6];
  const R = plant ? 44 : 56;
  const sap = blob(curve([[-36, -112], [70, -122], [146, -84], [152, 20], [136, 96], [30, 118], [-70, 100], [-96, 34], [-52, -24]], true));
  const power: (readonly [number, number, number])[] = plant ? [[-96, 138, 0.1], [176, -42, 1.5]] : [[-140, 64, -0.7], [92, -112, 0.35], [36, 112, 0.1]];
  const green: (readonly [number, number, number])[] = [[-166, 22, 1.5], [-6, -146, 0.05], [92, -146, -0.05], [172, 60, 1.4], [84, 142, 0.1], [-150, 96, 0.9]];
  const golgi: At = plant ? [-4, 132] : [104, -10];
  const names: Named[] = [
    { name: 'Nucleus', at: [core[0] - R * 0.72, core[1] - R * 0.62], side: 'left' },
    { name: 'Cell membrane', at: plant ? [-196, 128] : [-196, 78], side: 'left' },
    { name: 'Mitochondrion', at: plant ? [176, -56] : [104, -122], side: 'right', more: 'gives energy' },
    { name: 'Golgi body', at: plant ? [30, 146] : [122, -10], side: 'right', more: 'packs and sends' },
    { name: 'Rough ER', at: plant ? [-60, -104] : [-120, -44], side: 'left', more: 'makes proteins' },
    ...(plant
      ? [{ name: 'Cell wall', at: [-206, 60] as At, side: 'left' as const }, { name: 'Chloroplast', at: [190, 68] as At, side: 'right' as const, more: 'makes sugar' }, { name: 'Vacuole', at: [128, 6] as At, side: 'right' as const, more: 'holds water' }, { name: 'Cytoplasm', at: [188, 128] as At, side: 'right' as const }]
      : [{ name: 'Lysosome', at: [100, 84] as At, side: 'right' as const, more: 'breaks waste down' }, { name: 'Centrioles', at: [48, 58] as At, side: 'right' as const }, { name: 'Ribosomes', at: [-96, 116] as At, side: 'left' as const }, { name: 'Cytoplasm', at: [-152, -86] as At, side: 'left' as const }]),
  ];
  const { tag, tone } = tags(sheet, s, names, { left: -246, right: 250, top: -150, bottom: 150 }, 'Nucleus');
  // The cytoplasm keeps clear of what floats in it.
  const busy: Far[] = [oval(...core, R + 48, R + 44), oval(...golgi, plant ? 46 : 52, plant ? 18 : 48), ...power.map(([x, y, a]) => oval(x, y, 38, 21, a)), ...(plant ? [sap, ...green.map(([x, y, a]) => oval(x, y, 33, 21, a))] : [oval(84, 84, 22), oval(34, 58, 26)])];
  if (plant) sheet.part(() => { body(sheet, skin, all, { rim: 1, every: 8.4, tone: tone('Cell wall') }); tag('Cell wall'); });
  const inner: Far = plant ? (x, y) => skin(x, y) + 11 : skin;
  sheet.part(() => { body(sheet, inner, all, { rim: plant ? 0.44 : 0.78, tone: tone('Cell membrane') }); tag('Cell membrane'); });
  sheet.part(() => { body(sheet, cut(inner, ...busy), all, { rim: 0, fill: 0.2, pad: 9, tone: tone('Cytoplasm', 'soft') }); tag('Cytoplasm'); });
  if (plant) sheet.part(() => { body(sheet, sap, all, { rim: 0.5, fill: (d) => 0.16 + 0.34 * Math.max(0, 1 - d / 44), pad: 8, tone: tone('Vacuole'), inner: tone('Vacuole', 'soft') }); tag('Vacuole'); });
  sheet.part(() => {
    const far = (r: number) => ring(core[0], core[1], R + r, R + r - 2, 0, plant ? -2 : 1.7, plant ? 0.75 : 4.9, 40);
    for (const r of [13, 25, 37]) stamp(pen, beads(far(r), 0.42, 6), 0, 0, tone('Rough ER'));
    for (const r of [19, 31]) stamp(pen, beads(far(r), 0.62, 13), 0, 0, tone('Rough ER', 'soft'));
    tag('Rough ER');
  });
  sheet.part(() => {
    body(sheet, oval(...core, R), [core[0] - R, core[1] - R, core[0] + R, core[1] + R], { rim: 0.8, tone: tone('Nucleus'), fill: (_, x, y) => (Math.hypot(x - core[0] - 14, y - core[1] - 8) < 24 ? 0 : 0.34 + 0.26 * noise(x, y)) });
    stamp(pen, round(16, 0.95, 6.6), core[0] + 14, core[1] + 8, tone('Nucleus'));
    tag('Nucleus');
  });
  sheet.part(() => {
    const own = [0, 1, 2, 3, 4].flatMap((i) => beads(plant ? ring(golgi[0], golgi[1] - 14 + i * 7.4, 44 - Math.abs(i - 1) * 5, 13, 0, 0.35, Math.PI - 0.35, 16) : ring(golgi[0] - 52 + i * 12, golgi[1], 26, 46 - Math.abs(i - 1) * 5, 0, -1.1, 1.1, 20), 0.66, 6.2));
    stamp(pen, own, 0, 0, tone('Golgi body'));
    tag('Golgi body');
  });
  sheet.part(() => { sheet.live(all, (t, put) => power.forEach(([x, y, a], i) => { const [dx, dy] = drift(i, t, 2); stamp(put, POWER, x + dx, y + dy, tone('Mitochondrion'), a + 0.05 * Math.sin(t * 0.7 + i)); })); tag('Mitochondrion'); });
  if (plant) sheet.part(() => { sheet.live(all, (t, put) => green.forEach(([x, y, a], i) => { const [dx, dy] = drift(i + 9, t, 2.4); stamp(put, GREEN, x + dx, y + dy, tone('Chloroplast'), a); })); tag('Chloroplast'); });
  else {
    sheet.part(() => { stamp(pen, round(17, 0.7, 6.6), 84, 84, tone('Lysosome')); stamp(pen, round(13.5, 0.7, 6.6), -4, -118, tone('Lysosome')); tag('Lysosome'); });
    // Two short bundles, one across the other.
    sheet.part(() => { for (const d of [-6, 0, 6]) { sheet.row([[18, 50 + d], [40, 50 + d]], { size: 0.62, every: 5.6, tone: tone('Centrioles') }); sheet.row([[48 + d, 50], [48 + d, 72]], { size: 0.62, every: 5.6, tone: tone('Centrioles') }); } tag('Centrioles'); });
    sheet.part(() => { for (let i = 0; i < 26; i++) { const [a, r] = [noise(i, 5) * TAU, 0.72 + 0.16 * noise(i, 6)]; const [x, y] = [Math.cos(a) * 200 * r, Math.sin(a) * 152 * r]; if (busy.every((f) => f(x, y) > 6)) sheet.dot(x, y, 0.8, tone('Ribosomes')); } sheet.dot(-96, 116, 0.8, tone('Ribosomes')); sheet.dot(-88, 124, 0.8, tone('Ribosomes')); tag('Ribosomes'); });
  }
  // What is packed in the Golgi body goes to the skin; in a plant the sap streams around its vacuole.
  const way = along(plant ? ring(24, -2, 146, 134, 0, 0, TAU, 80) : curve([[118, -14], [150, -40], [172, -66], [196, -72]]));
  sheet.part(() => sheet.live(all, (t, put) => {
    if (plant) for (let i = 0; i < 26; i++) { const [x, y] = way((noise(i, 8) + t * 0.018) % 1); put(x, y, 0.5, 'soft'); }
    else for (let i = 0; i < 3; i++) { const k = (t * 0.12 + i / 3) % 1; const [x, y] = way(k); for (let j = 0; j < 7; j++) put(x + 6 * Math.cos((j * TAU) / 7), y + 6 * Math.sin((j * TAU) / 7), 0.5 * during(k, 0, 0.15) * (1 - during(k, 0.9, 1)), 'ink'); }
  }));
  return sheet;
}

export function bacterium(s: MoreOf<'bacterium'>): Sheet {
  const sheet = new Sheet();
  const pen = onto(sheet);
  const box: Box = [-184, -112, 184, 112];
  const rod: Far = (x, y) => outside(x, y, 0, 0, 336, 184, 92);
  const names: Named[] = [
    { name: 'Pili', at: [-96, -106], side: 'left' }, { name: 'Capsule', at: [-162, -30], side: 'left' }, { name: 'Cell wall', at: [-148, 26], side: 'left' }, { name: 'Cell membrane', at: [-118, 56], side: 'left' },
    { name: 'DNA', at: [46, -30], side: 'right', more: 'one ring, no nucleus' }, { name: 'Plasmid', at: [112, 26], side: 'right' }, { name: 'Ribosomes', at: [56, 52], side: 'right' }, { name: 'Flagellum', at: [262, 0], side: 'right', more: 'spins to swim' },
  ];
  const { tag, tone } = tags(sheet, s, names, { left: -212, right: 306, top: -110, bottom: 100, wide: 112 }, 'DNA');
  sheet.part(() => {
    // Short hairs all around, but not where the tail stands.
    for (const [x, y, ux, uy] of [...[-96, -64, -32, 0, 32, 64].flatMap((x) => [[x, -92, 0, -1], [x, 92, 0, 1]] as const), ...[0.8, 1.15, 1.98, 2.34].map((a) => [-76 - 92 * Math.sin(a), 92 * Math.cos(a), -Math.sin(a), Math.cos(a)] as const)]) sheet.row([[x + ux * 5, y + uy * 5], [x + ux * 21 + 2, y + uy * 21]], { size: 0.36, every: 5, tone: tone('Pili') });
    tag('Pili');
  });
  sheet.part(() => { body(sheet, rod, box, { rim: 0.46, tone: tone('Capsule', 'soft') }); tag('Capsule'); });
  sheet.part(() => { body(sheet, (x, y) => rod(x, y) + 13, box, { rim: 1, every: 8.2, tone: tone('Cell wall') }); tag('Cell wall'); });
  sheet.part(() => { body(sheet, (x, y) => rod(x, y) + 25, box, { rim: 0.5, tone: tone('Cell membrane') }); tag('Cell membrane'); });
  const coil = curve(Array.from({ length: 46 }, (_, i): At => { const a = (i / 46) * TAU; const r = 1 + 0.42 * Math.sin(a * 9) + 0.16 * Math.sin(a * 5 + 1); return [-34 + 66 * r * Math.cos(a), -4 + 29 * r * Math.sin(a)]; }), true, 6);
  const rings: readonly At[] = [[98, 26], [92, -34]];
  sheet.part(() => {
    for (let i = 0; i < 90; i++) { const [x, y] = [-140 + 280 * noise(i, 1), -58 + 116 * noise(i, 2)]; if (oval(-34, -4, 100, 48)(x, y) > 0 && rod(x, y) < -36 && rings.every((p) => Math.hypot(p[0] - x, p[1] - y) > 22)) sheet.dot(x, y, 0.6, tone('Ribosomes', 'soft')); }
    sheet.dot(56, 52, 0.7, tone('Ribosomes', 'soft'));
    tag('Ribosomes');
  });
  sheet.part(() => { sheet.row(coil, { size: 0.5, every: 5.6, tone: tone('DNA'), flow: true }); tag('DNA'); });
  sheet.part(() => { for (const [x, y] of rings) stamp(pen, beads(ring(x, y, 13), 0.56, 6), 0, 0, tone('Plasmid')); tag('Plasmid'); });
  // The tail turns like a screw, so its waves run outward.
  sheet.part(() => { sheet.live([164, -34, 296, 40], (t, put) => { for (let x = 0; x <= 122; x += 4.4) put(170 + x, 2 + Math.min(1, x / 40) * 22 * Math.sin(x / 14 - t * 5), 0.74, tone('Flagellum')); }); sheet.dot(166, 2, 1.6, tone('Flagellum')); tag('Flagellum'); });
  return sheet;
}

export function virus(s: MoreOf<'virus'>): Sheet {
  const sheet = new Sheet();
  return s.kind === 'enveloped' ? enveloped(sheet, s) : phage(sheet, s);
}
function enveloped(sheet: Sheet, s: MoreOf<'virus'>): Sheet {
  const [R, all]: [number, Box] = [112, [-172, -172, 172, 172]];
  const names: Named[] = [
    { name: 'Spike', at: [-116, -96], side: 'left', more: 'the key to a cell' }, { name: 'Envelope', at: [-108, 30], side: 'left', more: 'taken from a cell' },
    { name: 'Capsid', at: [70, -36], side: 'right', more: 'a shell of proteins' }, { name: 'Genes', at: [38, 22], side: 'right', more: 'RNA or DNA' },
  ];
  const { tag, tone } = tags(sheet, s, names, { left: -196, right: 196, top: -110, bottom: 110 }, 'Spike');
  sheet.part(() => { sheet.row(ring(0, 0, R), { size: 0.9, every: 8, tone: tone('Envelope') }); sheet.row(ring(0, 0, R - 11), { size: 0.62, every: 8, tone: tone('Envelope') }); tag('Envelope'); });
  const shell = (r: number) => Array.from({ length: 7 }, (_, i): At => [r * Math.sin((i * TAU) / 6), -r * Math.cos((i * TAU) / 6)]);
  sheet.part(() => { sheet.row(shell(80), { size: 0.8, every: 8, tone: tone('Capsid') }); tag('Capsid'); });
  sheet.part(() => { sheet.row(curve(Array.from({ length: 12 }, (_, i): At => { const [y, k] = [-48 + (i * 96) / 11, i % 2 === 0 ? -1 : 1]; return [k * (50 - Math.abs(y) * 0.5), y]; }), false, 12), { size: 0.62, every: 6.4, tone: tone('Genes'), flow: true }); tag('Genes'); });
  const many = 20;
  sheet.part(() => {
    // It rolls about in the water, never quite still.
    sheet.live(all, (t, put) => { for (let i = 0; i < many; i++) {
      const a = (i * TAU) / many + 0.1 * Math.sin(t * 0.5) + 0.02 * Math.sin(t * 2 + i * 2);
      const [c, z] = [Math.cos(a), Math.sin(a)];
      for (const [r, w, size] of [[R + 9, 0, 0.6], [R + 16, 0, 0.6], [R + 23, 0, 0.7], [R + 31, -6.4, 0.95], [R + 31, 6.4, 0.95], [R + 38, 0, 1.05], [R + 30, 0, 0.8]] as const) put(c * r - z * w, z * r + c * w, size, tone('Spike'));
    } });
    tag('Spike');
  });
  return sheet;
}
/** A virus that lands on bacteria and shoots its DNA in. */
function phage(sheet: Sheet, s: MoreOf<'virus'>): Sheet {
  const pen: Pen = onto(sheet);
  const names: Named[] = [
    { name: 'Head', at: [-58, -128], side: 'left' }, { name: 'DNA', at: [22, -128], side: 'right', more: 'its genes' }, { name: 'Tail', at: [14, -26], side: 'right', more: 'pushes the DNA in' },
    { name: 'Tail fibres', at: [-98, 22], side: 'left', more: 'find the right cell' }, { name: 'Bacterium', at: [128, 116], side: 'right' },
  ];
  const { tag, tone } = tags(sheet, s, names, { left: -170, right: 190, top: -130, bottom: 130 }, 'DNA');
  const wall: Far = oval(0, 360, 420, 276);
  sheet.part(() => { const ground = ring(0, 360, 420, 276, 0, -Math.PI / 2 - 0.4, -Math.PI / 2 + 0.4, 40); for (const [d, size] of [[0, 1], [10, 0.5]] as const) sheet.row(ground.map(([x, y]): At => [x, y + d]), { size, every: 8, tone: tone('Bacterium') }); body(sheet, wall, [-160, 60, 160, 176], { rim: 0, fill: (d, x) => 0.5 * Math.max(0, 1 - d / 96) * Math.min(1, (168 - Math.abs(x)) / 60), pad: 18, tone: tone('Bacterium') }); tag('Bacterium'); });
  const legs: readonly (readonly At[])[] = [[[-10, 64], [-58, 4], [-108, 26], [-136, 104]], [[-8, 64], [-34, 24], [-62, 44], [-76, 92]], [[8, 64], [34, 24], [62, 44], [76, 92]], [[10, 64], [58, 4], [108, 26], [136, 104]]];
  sheet.part(() => { legs.forEach((l) => sheet.row(l, { size: 0.56, every: 6, tone: tone('Tail fibres') })); tag('Tail fibres'); });
  sheet.part(() => { for (let y = -62; y <= 56; y += 9) for (const [x, k] of [[-13, 0.8], [13, 0.8]] as const) sheet.dot(x, y, k, tone('Tail')); stamp(pen, beads([[-20, -70], [20, -70]], 0.9, 8), 0, 0, tone('Tail')); stamp(pen, beads([[-22, 66], [22, 66]], 1, 8), 0, 0, tone('Tail')); tag('Tail'); });
  const head: At[] = [[0, -214], [58, -182], [58, -112], [0, -80], [-58, -112], [-58, -182], [0, -214]];
  sheet.part(() => { sheet.row(head, { size: 0.95, every: 8, tone: tone('Head') }); for (const [a, b] of [[head[1], head[5]], [head[5], head[3]], [head[3], head[1]]]) sheet.row([a, b], { size: 0.24, every: 8, tone: tone('Head', 'soft') }); tag('Head'); });
  // The thread leaves the head, runs down the tail and coils up in the cell.
  const thread = curve([...Array.from({ length: 13 }, (_, i): At => [(i % 2 === 0 ? -1 : 1) * 34, -186 + i * 7]), [0, -92], [0, -60], [0, 0], [0, 70], [0, 92], [-40, 104], [30, 114], [-46, 124], [38, 134], [-30, 146], [24, 154]], false, 10);
  const at = along(thread);
  sheet.part(() => { sheet.live([-62, -200, 62, 162], (t, put) => { const k = 0.5 * during(t % 9, 0.4, 6.4); for (let i = 0; i < 96; i++) put(...at(k + (i / 96) * 0.5), 0.72, tone('DNA')); }); tag('DNA'); });
  return sheet;
}
