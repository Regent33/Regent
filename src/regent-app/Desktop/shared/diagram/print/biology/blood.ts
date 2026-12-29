// Blood on its way: the heart, cut open so that one sees it pass the chambers,
// and the two loops it runs through the lungs and the body.
import type { MoreOf } from '../../kinds';
import { number } from '../lines';
import { type At, type Pen, Sheet, type Tone } from '../press';
import { along, beads, body, type Box, curve, cut, during, edge, type Far, melt, noise, oval, blob, ring, TAU, tube } from './shapes';
import { type Named, note, tags } from './tags';

/** One beat, from 0 to 1: first the upper chambers squeeze, then the lower ones. */
const BEAT = 1.25;
const squeeze = (t: number, lower: boolean): number => { const k = (t % BEAT) / BEAT; return lower ? during(k, 0.24, 0.36) * (1 - during(k, 0.52, 0.72)) : during(k, 0, 0.1) * (1 - during(k, 0.18, 0.3)); };

/** Cells that swim along a way, each a little beside its middle; hidden where something lies in front. */
function swim(pen: Pen, t: number, way: readonly (readonly [number, number, number, number, boolean])[], many: number, wide: number, tone: (k: number) => Tone, speed: number, seed: number): void {
  const n = way.length - 1;
  for (let i = 0; i < many; i++) {
    const k = (i / many + t * speed + 0.012 * Math.sin((t / BEAT) * TAU)) % 1;
    const [x, y, nx, ny, seen] = way[Math.round(k * n)];
    if (!seen) continue;
    const off = (noise(i, seed) - 0.5) * 2 * wide;
    pen(x + nx * off, y + ny * off, (0.86 + 0.3 * noise(i, seed + 1)) * during(k, 0, 0.03) * (1 - during(k, 0.97, 1)), tone(k));
  }
}
const way = (points: readonly At[], hidden: Far = () => 1): (readonly [number, number, number, number, boolean])[] => {
  const at = along(curve(points));
  return Array.from({ length: 321 }, (_, i) => { const [a, b] = [at((i - 1) / 320), at((i + 1) / 320)]; const long = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1; const [x, y] = at(i / 320); return [x, y, -(b[1] - a[1]) / long, (b[0] - a[0]) / long, hidden(x, y) > -3] as const; });
};

export function heart(s: MoreOf<'heart'>): Sheet {
  const sheet = new Sheet();
  const box: Box = [-184, -206, 196, 196];
  const RA = oval(-92, -32, 43, 52);
  const LA = oval(96, -44, 40, 33);
  const RV = blob(curve([[-84, 32], [-44, 14], [0, 12], [14, 46], [28, 92], [34, 126], [2, 122], [-46, 94], [-78, 64]], true));
  const LV = blob(curve([[44, 20], [78, 8], [118, 18], [132, 60], [116, 110], [78, 148], [58, 124], [48, 76]], true));
  const front = melt(8, tube(curve([[-14, 34], [-11, -14], [10, -50], [42, -88], [62, -102]]), 16), tube(curve([[42, -88], [80, -106], [120, -108], [172, -104]]), 11.5));
  const aorta = melt(6, tube(curve([[62, 34], [40, -14], [4, -58], [-20, -104], [-6, -148], [44, -168], [94, -150], [116, -112], [122, -74]]), 16.5), ...[16, 44, 72].map((x) => tube([[x, -160], [x + 3, -204]], 6)));
  const upper = tube([[-98, -206], [-96, -60]], 16);
  const lower = tube(curve([[-112, -6], [-122, 50], [-122, 196]]), 15);
  const back = tube([[50, -100], [-184, -104]], 11);
  const ahead = (f: Far): Far => (x, y) => f(x, y) - 5;
  // What lies in front hides what is behind it.
  const poor = melt(5, RA, RV, front, lower, upper, tube([[-74, -4], [-54, 36]], 15));
  const behind = cut(back, ahead(aorta), ahead(upper), ahead(front));
  const rich = melt(5, LA, LV, cut(aorta, ahead(front), (x, y) => LA(x, y) - 9), tube([[98, -20], [94, 24]], 15), tube([[96, -58], [196, -70]], 10), tube([[96, -34], [196, -30]], 10));
  const wall = melt(16, (x, y) => RV(x, y) - 13, (x, y) => LV(x, y) - 23, (x, y) => RA(x, y) - 7, (x, y) => LA(x, y) - 8);
  const names: Named[] = [
    { name: 'Upper vena cava', at: [-108, -168], side: 'left' }, { name: 'Pulmonary artery', at: [-150, -104], side: 'left', more: 'to the lungs' }, { name: 'Right atrium', at: [-116, -44], side: 'left' }, { name: 'Tricuspid valve', at: [-66, 14], side: 'left' }, { name: 'Right ventricle', at: [-52, 62], side: 'left' }, { name: 'Lower vena cava', at: [-130, 142], side: 'left' },
    { name: 'Aorta', at: [96, -156], side: 'right', more: 'to the body' }, { name: 'Pulmonary veins', at: [176, -68], side: 'right', more: 'from the lungs' }, { name: 'Left atrium', at: [118, -36], side: 'right' }, { name: 'Mitral valve', at: [104, 4], side: 'right' }, { name: 'Left ventricle', at: [112, 66], side: 'right' }, { name: 'Heart muscle', at: [118, 126], side: 'right' },
  ];
  const { tag, on } = tags(sheet, s, names, { left: -198, right: 210, top: -180, bottom: 160, wide: 116 }, 'Left ventricle');
  sheet.part(() => {
    body(sheet, cut(wall, (x, y) => poor(x, y) - 7, (x, y) => rich(x, y) - 7), box, { rim: 0, fill: on('Heart muscle') ? 0.86 : 0.6, tone: 'soft' });
    for (const [x, y] of edge(wall, box).flatMap((l) => beads(l, 1, 7.4))) if (Math.min(poor(x, y), rich(x, y), behind(x, y)) > 7) sheet.dot(x, y, 0.78);
    tag('Heart muscle');
  });
  const zones: [string, Far, Tone][] = [['Right atrium', RA, 'ink'], ['Right ventricle', RV, 'ink'], ['Left atrium', LA, 'sea'], ['Left ventricle', LV, 'sea']];
  /** The edge gives way when its chamber squeezes. */
  const rim = (f: Far, tone: Tone) => {
    const mids: readonly (readonly [Far, At, boolean])[] = [[RA, [-92, -32], false], [LA, [96, -44], false], [RV, [-28, 62], true], [LV, [88, 70], true]];
    const dots = edge(f, box).flatMap((l) => beads(l, 0.74, 7)).map(([x, y, size]) => ({ x, y, size, pull: mids.filter(([g]) => g(x, y) < 5).slice(0, 1) }));
    sheet.live(box, (t, put) => { const both_ = [squeeze(t, false), squeeze(t, true)]; for (const { x, y, size, pull } of dots) { const m = pull[0]; const k = m === undefined ? 0 : 0.085 * both_[m[2] ? 1 : 0]; put(m === undefined ? x : x + (m[1][0] - x) * k, m === undefined ? y : y + (m[1][1] - y) * k, size, tone); } });
  };
  sheet.part(() => { rim(poor, 'ink'); for (const l of edge(behind, box)) sheet.row(l, { size: 0.6 }); body(sheet, behind, box, { rim: 0, fill: 0.2, pad: 5 }); tag('Pulmonary artery'); tag('Upper vena cava'); tag('Lower vena cava'); });
  sheet.part(() => { rim(rich, 'sea'); tag('Aorta'); tag('Pulmonary veins'); });
  for (const [name, f, tone] of zones) sheet.part(() => { body(sheet, f, box, { rim: 0, fill: on(name) ? 0.5 : 0.22, pad: 9, tone }); tag(name); });
  // Two flaps each: open while the blood passes, shut when it would run back.
  const flap = (put: Pen, at: At, down: number, tone: Tone, open: number, wide: number) => { for (const side of [-1, 1]) for (let j = 0; j < 4; j++) { const [px, py] = [side * (wide - j * (wide / 3.4) * (1 - open * 0.75)), j * (2.6 + 3 * open)]; put(at[0] + px * Math.cos(down) - py * Math.sin(down), at[1] + px * Math.sin(down) + py * Math.cos(down), 0.9, tone); } };
  sheet.part(() => {
    sheet.live(box, (t, put) => {
      const up = squeeze(t, true);
      flap(put, [-66, 12], -0.42, 'ink', 1 - up, 15); flap(put, [97, 0], 0.08, 'sea', 1 - up, 15);
      flap(put, [-13, 6], Math.PI, 'ink', up, 15); flap(put, [51, 8], Math.PI - 0.5, 'sea', up, 15);
    });
    tag('Tricuspid valve'); tag('Mitral valve');
  });
  const ways = [
    way([[-97, -204], [-97, -110], [-94, -36], [-68, 10], [-48, 52], [-6, 96], [4, 60], [-10, 20], [-11, -14], [10, -50], [42, -88], [80, -106], [172, -104]]),
    way([[-122, 194], [-122, 60], [-106, -14], [-70, 4], [-44, 46], [8, 104], [2, 50], [-14, 10], [-8, -20], [12, -52], [40, -86], [30, -101], [-60, -102], [-182, -104]], (x, y) => (x < 34 && y < -90 ? Math.min(aorta(x, y), upper(x, y)) : 1)),
    way([[194, -70], [110, -58], [97, -30], [94, 24], [92, 80], [82, 122], [66, 84], [60, 32], [40, -14], [4, -58], [-20, -104], [-6, -148], [44, -168], [94, -150], [116, -112], [121, -84]], front),
    way([[194, -30], [112, -36], [97, -10], [96, 40], [104, 92], [80, 130], [62, 92], [58, 30], [38, -16], [4, -58], [-20, -104], [-6, -148], [30, -164], [45, -178], [47, -202]], front),
  ];
  sheet.part(() => sheet.live(box, (t, put) => ways.forEach((w, i) => swim(put, t, w, 30, i < 2 ? 8 : 9, () => (i < 2 ? 'ink' : 'sea'), 0.085, i * 3 + 1))));
  if (s.labels) sheet.part(() => { sheet.dot(-150, 226, 1.3); sheet.text(-138, 226, 'little oxygen', { size: 14, anchor: 'start' }); sheet.dot(28, 226, 1.3, 'sea'); sheet.text(40, 226, 'much oxygen', { size: 14, anchor: 'start' }); });
  return sheet;
}

export function circulation(s: MoreOf<'circulation'>): Sheet {
  const sheet = new Sheet();
  // Two loops that meet in the heart: over the lungs, and through the body.
  const small = ring(0, -104, 124, 86, 0, Math.PI / 2 + 0.24, Math.PI * 2.5 - 0.24, 40);
  const large = ring(0, 130, 142, 96, 0, -Math.PI / 2 + 0.22, Math.PI * 1.5 - 0.22, 40);
  const change = (k: number, first: Tone, then: Tone): Tone => (k < 0.5 ? first : then);
  const loops = [{ line: curve(small), first: 'ink' as Tone, then: 'sea' as Tone }, { line: curve(large), first: 'sea' as Tone, then: 'ink' as Tone }];
  loops.forEach(({ line, first, then }, n) => sheet.part(() => {
    const at = along(line);
    // Two walls; in the middle the vessel splits into many fine ones.
    const steps = 118;
    for (let i = 0; i <= steps; i++) {
      const k = i / steps;
      const [a, b] = [at(Math.max(0, k - 0.004)), at(Math.min(1, k + 0.004))];
      const long = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
      const [nx, ny] = [-(b[1] - a[1]) / long, (b[0] - a[0]) / long];
      const [x, y] = at(k);
      const fine = during(k, 0.36, 0.46) * (1 - during(k, 0.54, 0.64));
      for (const side of [-1, 1]) sheet.dot(x + nx * side * (11 + 17 * fine), y + ny * side * (11 + 17 * fine), 0.62, change(k, first, then));
      if (fine > 0.6) for (const d of [-14, 0, 14]) sheet.dot(x + nx * d, y + ny * d, 0.34, 'soft');
    }
    const w = way(n === 0 ? small : large);
    sheet.live([-160, n === 0 ? -224 : 0, 160, n === 0 ? 10 : 258], (t, put) => {
      swim(put, t, w, 74, 6.5, (k) => change(k, first, then), 0.05, n * 5 + 1);
    });
    if (n === 0) { sheet.text(0, -122, 'Lungs', { size: 18, weight: 670 }); if (s.labels) note(sheet, 0, -100, 'oxygen comes in', 130, { size: 14 }); }
    else { sheet.text(0, 140, 'Body', { size: 18, weight: 670 }); if (s.labels) note(sheet, 0, 162, 'oxygen is used', 130, { size: 14 }); }
  }));
  sheet.part(() => {
    const shape = curve([[0, -26], [30, -42], [56, -26], [52, 10], [0, 56], [-52, 10], [-56, -26], [-30, -42]], true);
    const f = blob(shape);
    sheet.cover(`M${shape.map(([x, y]) => `${x.toFixed(1)} ${y.toFixed(1)}`).join('L')}z`);
    sheet.live([-62, -48, 62, 62], (t, put) => { const k = 1 - 0.06 * squeeze(t, true); for (const [x, y] of beads(shape, 1, 7)) if (Math.abs(x) > 3) put(x * k, y * k, 0.95, x < 0 ? 'ink' : 'sea'); for (let y = -22; y <= 48; y += 7) put(0, y * k, 0.8, 'ink'); });
    body(sheet, (x, y) => Math.max(f(x, y), x + 4), [-60, -46, 60, 60], { rim: 0, fill: 0.5, pad: 9, tone: 'ink' });
    body(sheet, (x, y) => Math.max(f(x, y), 4 - x), [-60, -46, 60, 60], { rim: 0, fill: 0.5, pad: 9, tone: 'sea' });
  });
  const words = (y: number, name: string, what: string, side: -1 | 1) => sheet.part(() => { sheet.text(side * 172, y, name, { size: 17, weight: 660, anchor: side < 0 ? 'end' : 'start' }); if (s.labels) note(sheet, side * 172, y + 22, what, 158, { size: 14, anchor: side < 0 ? 'end' : 'start' }); });
  words(-128, 'Small loop', 'from the right half of the heart to the lungs and back', -1);
  words(112, 'Large loop', 'from the left half to the whole body and back', 1);
  const litres = (s.rate * s.stroke) / 1000;
  sheet.part(() => { sheet.text(172, -128, `${number(Number(litres.toPrecision(2)))} litres a minute`, { size: 17, weight: 660, anchor: 'start', tone: 'sea' }); note(sheet, 172, -106, `${number(s.rate)} beats, ${number(s.stroke)} ml each`, 158, { size: 14, anchor: 'start' }); });
  return sheet;
}
