// Parts of a cell from close by: the power plant, the green solar plant, and
// the skin with its doors.
import type { MoreOf } from '../../kinds';
import { wrap } from '../lines';
import { type At, clamp, Sheet } from '../press';
import { beads, body, type Box, curve, cut, drift, during, edge, type Far, grains, blob, mix, noise, onto, oval, ring, round, smooth, stamp, TAU, tube } from './shapes';
import { meant, type Named, tags } from './tags';

export function mitochondrion(s: MoreOf<'mitochondrion'>): Sheet {
  const sheet = new Sheet();
  const box: Box = [-244, -126, 244, 126];
  const skin = blob(curve([[-232, 6], [-204, -72], [-120, -108], [0, -106], [120, -112], [208, -72], [234, 4], [204, 74], [116, 108], [0, 104], [-124, 110], [-206, 78]], true));
  // The inner skin is folded: fingers reach in from above and below in turn.
  const folds = [-168, -122, -76, -30, 16, 62, 108, 154].map((x, i) => { const up = i % 2 === 0 ? -1 : 1; const deep = 58 + 18 * noise(i, 4) - Math.max(0, Math.abs(x) - 110) * 0.5; return tube(curve([[x, up * 120], [x + 5, up * 60], [x - 4, up * (96 - deep - 60)]]), (k) => 8 + 3 * Math.sin(k * 3)); });
  const matrix: Far = cut((x, y) => skin(x, y) + 19, ...folds);
  const names: Named[] = [
    { name: 'Outer membrane', at: [-226, 30], side: 'left' }, { name: 'Inner membrane', at: [-196, -62], side: 'left', more: 'folded: more room for work' }, { name: 'Matrix', at: [-98, 40], side: 'left', more: 'the space inside' },
    { name: 'ATP synthase', at: [136, -36], side: 'right', more: 'the turbines that make ATP' }, { name: 'DNA', at: [191, 14], side: 'right', more: 'its own genes' }, { name: 'Space between', at: [170, 86], side: 'right' },
  ];
  const { tag, tone } = tags(sheet, s, names, { left: -262, right: 262, top: -96, bottom: 92, wide: 104 }, 'Inner membrane');
  sheet.part(() => { body(sheet, skin, box, { rim: 0.95, every: 8.2, tone: tone('Outer membrane') }); tag('Outer membrane'); });
  sheet.part(() => { body(sheet, matrix, box, { rim: 0, fill: 0.24, pad: 11, tone: tone('Matrix', 'soft') }); tag('Matrix'); });
  sheet.part(() => { body(sheet, matrix, box, { rim: 0.66, every: 6.6, tone: tone('Inner membrane') }); tag('Inner membrane'); });
  sheet.part(() => { if (s.labels) tag('Space between'); });
  sheet.part(() => { for (const line of edge((x, y) => matrix(x, y) + 7, box)) sheet.row(line, { size: 0.9, every: 25, tone: tone('ATP synthase') }); tag('ATP synthase'); });
  sheet.part(() => { stamp(onto(sheet), beads(ring(182, 6, 10, 13), 0.6, 5.6), 0, 0, tone('DNA')); tag('DNA'); });
  // Pairs of dots leave the folds and go out: energy for the cell.
  const starts = folds.map((_, i): readonly [At, At] => { const x = -146 + i * 44; const up = i % 2 === 0 ? 1 : -1; return [[x, up * 26], [x + 14, up * 150]]; });
  sheet.part(() => {
    sheet.live([-190, -156, 204, 156], (t, put) => starts.forEach(([a, b], i) => { const k = (t * 0.16 + noise(i, 6)) % 1; const [x, y] = mix(a, b, k); const size = 1.6 * during(k, 0, 0.12) * (1 - during(k, 0.82, 1)); for (const d of [-7, 0, 7]) put(x + d, y, d === 0 ? size : size * 0.7, 'sea'); }));
    sheet.text(0, 184, 'Sugar + oxygen → CO2 + water + ATP', { size: 17, weight: 640, chem: true });
  });
  return sheet;
}

export function chloroplast(s: MoreOf<'chloroplast'>): Sheet {
  const sheet = new Sheet();
  const box: Box = [-240, -130, 240, 130];
  const skin = oval(0, 0, 230, 118);
  const stacks: readonly (readonly [number, number, number])[] = [[-150, -14, 5], [-84, 34, 6], [-66, -48, 5], [2, -6, 7], [70, 46, 5], [80, -44, 6], [150, 6, 6]];
  const names: Named[] = [
    { name: 'Outer membrane', at: [-208, -50], side: 'left' }, { name: 'Inner membrane', at: [-212, 14], side: 'left' }, { name: 'Stroma', at: [-120, 78], side: 'left', more: 'here sugar is built' },
    { name: 'Granum', at: [100, -62], side: 'right', more: 'a stack of thylakoids' }, { name: 'Thylakoid', at: [172, 2], side: 'right', more: 'here light is caught' }, { name: 'Starch', at: [132, 78], side: 'right', more: 'stored sugar' },
  ];
  const { tag, tone } = tags(sheet, s, names, { left: -256, right: 256, top: -92, bottom: 96, wide: 104 }, 'Granum');
  const disc = tone('Thylakoid') === 'sea' ? 'sea' : tone('Granum');
  sheet.part(() => { body(sheet, skin, box, { rim: 0.95, every: 8.2, tone: tone('Outer membrane') }); tag('Outer membrane'); });
  sheet.part(() => { body(sheet, (x, y) => skin(x, y) + 13, box, { rim: 0.52, tone: tone('Inner membrane') }); tag('Inner membrane'); });
  const busy: Far[] = [...stacks.map(([x, y, n]): Far => (px, py) => Math.max(Math.abs(px - x) - 34, Math.abs(py - y) - n * 4.8 - 6)), oval(114, 82, 30, 18)];
  sheet.part(() => { body(sheet, cut((x, y) => skin(x, y) + 13, ...busy), box, { rim: 0, fill: 0.24, pad: 9, tone: tone('Stroma', 'soft') }); tag('Stroma'); });
  // Thin bridges join the stacks.
  sheet.part(() => { for (const [a, b] of [[0, 1], [0, 2], [1, 3], [2, 3], [3, 4], [3, 5], [4, 6], [5, 6]]) { const [p, q] = [stacks[a], stacks[b]]; const y = (p[1] + q[1]) / 2; sheet.row([[p[0] + 26, clamp(y, p[1] - p[2] * 4, p[1] + p[2] * 4)], [q[0] - 26, clamp(y, q[1] - q[2] * 4, q[1] + q[2] * 4)]], { size: 0.44, every: 6, tone: disc }); } });
  stacks.forEach(([x, y, n], i) => sheet.part(() => {
    for (let j = 0; j < n; j++) for (let d = -26; d <= 26; d += 6.5) sheet.dot(x + d + (j % 2) * 1.6, y + (j - (n - 1) / 2) * 9.8, Math.abs(d) > 25 ? 0.5 : 0.98, disc);
    if (i === 5) tag('Granum');
    if (i === 6) tag('Thylakoid');
  }));
  sheet.part(() => { body(sheet, oval(114, 82, 21, 11), [84, 64, 144, 100], { rim: 0.6, every: 6, fill: 0.6, pad: 5, pitch: 6, tone: tone('Starch') }); tag('Starch'); });
  sheet.part(() => {
    // Light comes down in waves and ends in the stacks; pairs of oxygen rise.
    sheet.live([-252, -186, 190, 60], (t, put) => {
      [0, 1, 2, 3, 5].forEach((n, i) => { const [x, y, high] = stacks[n]; const to: At = [x, y - high * 5 - 8]; const from: At = [to[0] - (to[1] + 176) * 0.5, -176]; const long = to[1] + 176; const k = (t * 0.3 + [0, 0.62, 0.28, 0.45, 0.8][i]) % 1; for (let j = 0; j < 19; j++) { const q = (k * (long + 90) - j * 4.4) / long; if (q < 0 || q > 1) continue; const [px, py] = mix(from, to, q); const w = 5 * Math.sin((q * long) / 7.6); put(px + w * 0.9, py - w * 0.45, 0.66 * during(j, 19, 14), 'sea'); } });
      stacks.slice(3).forEach(([x, y], i) => { const k = (t * 0.13 + noise(i, 9)) % 1; const [px, py] = mix([x, y - 26], [x + 26, -170], k); const size = 1.1 * during(k, 0.1, 0.25) * (1 - during(k, 0.85, 1)); put(px - 4, py, size, 'ink'); put(px + 4, py, size, 'ink'); });
    });
    sheet.text(-216, -192, 'Light in', { size: 14, weight: 620 });
    sheet.text(150, -192, 'Oxygen out', { size: 14, weight: 620 });
    sheet.text(0, 156, 'CO2 + water + light → sugar + oxygen', { size: 17, weight: 640, chem: true });
  });
  return sheet;
}

const LOBE = [...beads(ring(0, 0, 13, 45), 0.72, 6.6), ...grains(oval(0, 0, 13, 45), [-13, -45, 13, 45], 0.5, 6, 7)];
/** A skin of fat with three ways through: by itself, by a door, and by a pump. */
export function membrane(s: MoreOf<'membrane'>): Sheet {
  const sheet = new Sheet();
  const pen = onto(sheet);
  const [W, free, door, pump, mast] = [344, -196, -52, 116, 262];
  const NAMES = ['Diffusion', 'Channel', 'Pump', 'Receptor', 'Fat layer'];
  const lit = meant(s.mark, NAMES, 'Pump');
  const tone = (n: string, other: 'ink' | 'soft' = 'ink') => (n === lit ? 'sea' : other);
  sheet.part(() => {
    for (let x = -W; x <= W; x += 16) {
      if (Math.abs(x - door) < 32 || Math.abs(x - pump) < 42 || Math.abs(x - mast) < 14) continue;
      for (const up of [-1, 1]) {
        sheet.dot(x, up * 38, 1.72, tone('Fat layer'));
        for (const d of [-3.6, 3.6]) for (let j = 0; j < 4; j++) sheet.dot(x + d + 1.4 * Math.sin(j * 2 + x), up * (28 - j * 6.6), 0.42, tone('Fat layer', 'soft'));
      }
    }
    if (s.labels) { sheet.text(-W, -146, 'Outside', { size: 15, weight: 620, tone: 'soft', anchor: 'start' }); sheet.text(-W, 116, 'Inside', { size: 15, weight: 620, tone: 'soft', anchor: 'start' }); }
  });
  const say = (x: number, name: string, what: string) => { sheet.text(x, 162, name, { size: 17, weight: name === lit ? 720 : 640 }); if (s.labels) sheet.lines(x, 193, wrap(what, 136, 13, 2), { size: 13, tone: 'soft' }, 1.25); };
  sheet.part(() => {
    // More of it outside than inside, so more goes in than out.
    sheet.live([free - 62, -122, free + 62, 122], (t, put) => { for (let i = 0; i < 13; i++) {
      const k = (t * 0.1 + i / 13) % 1;
      const [dx] = drift(i, t, 7);
      const y = i < 5 ? -108 + 216 * smooth(k) : (i < 11 ? -1 : 1) * (62 + 46 * noise(i, 2)) + drift(i, t, 5)[1];
      const [x, show] = [free - 52 + 104 * noise(i, 5) + dx * 0.6, i < 5 ? during(k, 0, 0.1) * (1 - during(k, 0.9, 1)) : 1];
      put(x - 3.6, y, 1.02 * show, tone('Diffusion')); put(x + 3.6, y, 1.02 * show, tone('Diffusion'));
    } });
    say(free, 'Diffusion', 'oxygen slips through by itself');
  });
  sheet.part(() => {
    for (const d of [-1, 1]) stamp(pen, LOBE, door + d * 19, 0, tone('Channel'));
    sheet.live([door - 62, -122, door + 62, 122], (t, put) => { for (let i = 0; i < 14; i++) {
      const k = (t * 0.14 + i / 6) % 1;
      if (i < 6) { const wide = Math.max(0, Math.abs(k * 216 - 108) - 46); put(door + (noise(i, 1) - 0.5) * Math.min(76, wide * 2.4), k * 216 - 108, 1.5 * during(k, 0, 0.1) * (1 - during(k, 0.9, 1)), tone('Channel')); }
      else { const [dx, dy] = drift(i, t, 6); put(door + (noise(i, 1) - 0.5) * 92 + dx, (i < 12 ? -1 : 1) * (70 + 34 * noise(i, 2)) + dy, 1.5, tone('Channel')); }
    } });
    say(door, 'Channel', 'a door for ions, from many to few');
  });
  sheet.part(() => {
    // Open to the inside it takes three sodium, flips, lets them out, takes two potassium.
    sheet.live([pump - 66, -126, pump + 66, 126], (t, put) => {
      const c = ((t + 2) % 7) / 7;
      const flip = during(c, 0.28, 0.4) - during(c, 0.74, 0.86);
      for (const d of [-1, 1]) stamp(put, LOBE, pump + d * 23, 0, tone('Pump'), d * 0.25 * (2 * flip - 1));
      const go = (from: number, a: number, b: number, e: number, f: number) => mix([0, from], [0, 0], during(c, a, b))[1] + (from > 0 ? -1 : 1) * 104 * during(c, e, f);
      for (let i = 0; i < 3; i++) { const y = go(104, 0.02 + i * 0.03, 0.2 + i * 0.03, 0.4, 0.58); put(pump + (i - 1) * (5 + Math.abs(y) * 0.16), y + (i === 1 ? 10 : 0), 1.7 * during(c, 0, 0.06) * (1 - during(c, 0.52, 0.6)), 'ink'); }
      for (let i = 0; i < 2; i++) { const y = go(-104, 0.52 + i * 0.04, 0.68 + i * 0.03, 0.86, 0.98); const show = during(c, 0.48, 0.56) * (1 - during(c, 0.93, 1)); for (let j = 0; j < 6; j++) put(pump + (i - 0.5) * (12 + Math.abs(y) * 0.2) + 4.4 * Math.cos((j * TAU) / 6), y + 4.4 * Math.sin((j * TAU) / 6), 0.6 * show, 'ink'); }
      const fuel = during(c, 0.1, 0.24) * (1 - during(c, 0.36, 0.44));
      for (let j = 0; j < 3; j++) put(pump + 62 - 22 * during(c, 0.1, 0.26) + (j - 1) * 0, 66 + j * 8, 1.05 * fuel, 'sea');
    });
    if (s.labels) { sheet.text(pump, -146, '3 sodium out, 2 potassium in', { size: 13, tone: 'soft' }); }
    say(pump, 'Pump', 'against the flow, driven by ATP');
  });
  sheet.part(() => {
    stamp(pen, LOBE, mast, 0, tone('Receptor'));
    const twig = (line: readonly At[]) => sheet.row(line, { size: 0.62, every: 7, tone: tone('Receptor') });
    twig([[mast, -52], [mast, -78]]); twig([[mast, -78], [mast - 18, -98], [mast - 18, -114]]); twig([[mast, -78], [mast + 18, -98], [mast + 18, -114]]);
    for (const [x, y] of [[-18, -118], [18, -118], [0, -82]]) stamp(pen, round(6, 0.8, 5), mast + x, y, tone('Receptor'));
    say(mast, 'Receptor', 'feels signals from outside');
  });
  return sheet;
}
