// The body keeps going: threads that pull a muscle together, antibodies that
// find their germ, and a loop that holds something steady.
import type { MoreOf } from '../../kinds';
import { width, wrap } from '../lines';
import { type At, Sheet, type Tone } from '../press';
import { along, beads, boxOf, curve, drift, during, longOf, onto, ring, round, stamp, TAU } from './shapes';
import { meant, type Named, note, pin, tags } from './tags';

export function muscle(s: MoreOf<'muscle'>): Sheet {
  const sheet = new Sheet();
  const lit = meant(s.mark, ['Actin', 'Myosin', 'Z line'], 'Myosin');
  const tone = (n: string): Tone => (n === lit ? 'sea' : 'ink');
  /** 0 at rest, 1 pulled together. */
  const pull = (t: number) => { const k = ((t + 0.9) % 4.4) / 4.4; return during(k, 0.08, 0.42) * (1 - during(k, 0.6, 0.94)); };
  // An arm that bends as its muscle gets short.
  const [sx, sy, ex, ey] = [-318, -112, -318, 44];
  const bone = (long: number) => [...beads([[0, -5], [long, -5]], 0.6, 7), ...beads([[0, 5], [long, 5]], 0.6, 7), ...round(9, 0.62, 6)];
  const [upper, fore, hand] = [bone(150), bone(104), round(15, 0.7, 6.4)];
  sheet.part(() => {
    stamp(onto(sheet), upper, ex, ey, 'ink', -Math.PI / 2);
    stamp(onto(sheet), round(13, 0.62, 6.4), sx, sy);
    sheet.live([-332, -124, -186, 176], (t, put) => {
      const p = pull(t);
      const a = 1.12 - 1.5 * p;
      stamp(put, fore, ex, ey, 'ink', a);
      stamp(put, hand, ex + 118 * Math.cos(a), ey + 118 * Math.sin(a), 'ink');
      const [top, end]: [At, At] = [[sx + 14, sy + 8], [ex + 32 * Math.cos(a) + 6 * Math.sin(a), ey + 32 * Math.sin(a) - 8 * Math.cos(a)]];
      const long = Math.hypot(end[0] - top[0], end[1] - top[1]);
      const [ux, uy] = [(end[0] - top[0]) / long, (end[1] - top[1]) / long];
      const thick = 10 + 12 * p;
      for (let i = 0; i <= 20; i++) { const k = i / 20; const w = thick * Math.max(0, Math.sin(Math.PI * during(k, 0.02, 0.98))) ** 0.8; const n = Math.max(0, Math.round((2 * w) / 6.4)); for (let j = 0; j <= n; j++) { const o = n === 0 ? 0 : -w + (2 * w * j) / n; const out = 6; put(top[0] + ux * long * k + -uy * o + -uy * -out, top[1] + uy * long * k + ux * o + ux * -out, 0.86, 'sea'); } }
    });
    sheet.text(-318, 192, 'Muscle', { size: 16, weight: 650, anchor: 'start' });
  });
  sheet.part(() => { sheet.row([[-268, -52], [-176, -76]], { size: 0.32, tone: 'soft', every: 7 }); sheet.row([[-268, -24], [-176, 76]], { size: 0.32, tone: 'soft', every: 7 }); });
  // Two pieces of one thread, thousands of times larger: Z lines, thin and thick threads.
  const [mid, thin, thick] = [82, 88, 66];
  const rows = [-54, -18, 18, 54];
  sheet.part(() => {
    sheet.live([mid - 262, -76, mid + 262, 76], (t, put) => {
      const p = pull(t);
      const half = 116 - 24 * p;
      for (const z of [-2, 0, 2]) for (let y = -68; y <= 68; y += 6.8) put(mid + z * half + (Math.round(y / 6.8) % 2 === 0 ? 2.4 : -2.4), y, 0.9, tone('Z line'));
      for (const c of [-1, 1]) {
        const m = mid + c * half;
        for (const y of rows) for (const side of [-1, 1]) for (let x = 7; x <= thin; x += 7.4) put(m + side * (half - x), y, 0.62, tone('Actin'));
        for (const y of [-36, 0, 36]) {
          for (let x = -thick; x <= thick; x += 7.4) for (const d of [-2.6, 2.6]) put(m + x, y + d, 0.95, tone('Myosin'));
          // The heads grab the thin threads and row them to the middle.
          for (const side of [-1, 1]) for (let x = 18; x <= thick; x += 12) for (const up of [-1, 1]) { const beat = p > 0.02 && p < 0.98 ? Math.sin(t * 9 + x) : 0.4; put(m + side * (x + 3.2 * beat), y + up * 9.4, 0.78, tone('Myosin')); }
        }
      }
    });
  });
  sheet.part(() => { pin(sheet, s, 'Z line', '', [mid, -122], [mid, -68], { lit: lit === 'Z line' }); pin(sheet, s, 'Actin', 'thin threads', [mid - 150, -140], [mid - 48, -54], { lit: lit === 'Actin' }); pin(sheet, s, 'Myosin', 'thick threads with heads that pull', [mid + 142, -150], [mid + 104, -36], { lit: lit === 'Myosin', wide: 134 }); });
  sheet.part(() => {
    sheet.live([mid - 8, 92, mid + 240, 104], (t, put) => { const half = 116 - 24 * pull(t); for (let x = 0; x <= 2 * half; x += 6.4) put(mid + x, 98, 0.5, 'soft'); for (const x of [0, 2 * half]) for (const y of [92, 104]) put(mid + x, y, 0.62, 'soft'); });
    sheet.text(mid + 104, 124, 'One sarcomere', { size: 15, weight: 640 });
    sheet.text(mid, 192, 'The threads slide past each other, none gets shorter', { size: 16, weight: 640 });
  });
  return sheet;
}

/** An antibody: two long chains that make a Y, two short ones beside its arms. */
const Y_LONG: readonly (readonly At[])[] = [[[-5, 92], [-5, 6], [-60, -62]], [[5, 92], [5, 6], [60, -62]]];
const Y_SHORT: readonly (readonly At[])[] = [[[-36, -8], [-75, -56]], [[36, -8], [75, -56]]];
export function antibody(s: MoreOf<'antibody'>): Sheet {
  const sheet = new Sheet();
  const names: Named[] = [
    { name: 'Binding site', at: [-68, -68], side: 'left', more: 'fits this germ and no other' }, { name: 'Light chain', at: [-52, -28], side: 'left' }, { name: 'Heavy chain', at: [-7, 52], side: 'left', more: 'calls cells that eat germs' },
  ];
  const { tag, tone } = tags(sheet, s, names, { left: -100, right: 90, top: -84, bottom: 70, wide: 116 }, 'Binding site');
  const bold = 1.2;
  sheet.part(() => { for (const l of Y_LONG) { sheet.row(l, { size: bold, every: 8.6, tone: tone('Heavy chain') }); } tag('Heavy chain'); });
  sheet.part(() => { for (const l of Y_SHORT) sheet.row(l, { size: 0.95, every: 7.6, tone: tone('Light chain') }); tag('Light chain'); });
  sheet.part(() => { for (const side of [-1, 1]) for (const [x, y] of [[59, -70], [66, -65], [73, -60], [80, -55], [55, -76], [83, -49]]) sheet.dot(side * x, y, 1.05, tone('Binding site')); tag('Binding site'); });
  sheet.part(() => { sheet.text(0, 128, 'Antibody', { size: 17, weight: 670 }); });
  // The germ, with its own mark all over; antibodies float in and hold on.
  const [cx, cy, R] = [300, -4, 62];
  const turn = (t: number) => 0.12 * Math.sin(t * 0.4);
  const knobs = 8;
  sheet.part(() => {
    sheet.live([cx - 92, cy - 92, cx + 92, cy + 92], (t, put) => {
      const a0 = turn(t);
      stamp(put, beads(ring(0, 0, R), 0.98, 7.8), cx, cy, 'ink', a0);
      stamp(put, ring(0, 0, 34, 24, 0.4, 0, TAU, 15).map(([x, y], i) => [x + 5 * Math.sin(i * 2), y + 5 * Math.cos(i * 3), 0.5] as const), cx, cy, 'soft', a0);
      for (let i = 0; i < knobs; i++) { const a = a0 + (i / knobs) * TAU; for (const [r, o, size] of [[R + 7, 0, 0.8], [R + 14, 0, 0.95], [R + 18, -5, 0.95], [R + 18, 5, 0.95], [R + 23, 0, 0.8]] as const) put(cx + r * Math.cos(a) - o * Math.sin(a), cy + r * Math.sin(a) + o * Math.cos(a), size, 'ink'); }
    });
    sheet.text(cx, 186, s.germ, { size: 17, weight: 670 });
    if (s.labels) note(sheet, cx, 208, 'marked like this it cannot enter cells, and gets eaten', 200);
  });
  const small = [...Y_LONG, ...Y_SHORT].flatMap((l) => beads(l.map(([x, y]): At => [x * 0.42, y * 0.42]), 0.8, 6));
  const tips: readonly At[] = [[-29, -27], [29, -27]];
  sheet.part(() => sheet.live([cx - 198, cy - 196, cx + 198, cy + 196], (t, put) => {
    for (let i = 0; i < 6; i++) {
      const k = (t * 0.11 + 0.62 + i / 6) % 1;
      const a = turn(t) + ((i * 3 + 0.5) / knobs) * TAU;
      const near = during(k, 0.04, 0.42);
      const show = during(k, 0, 0.08) * (1 - during(k, 0.92, 1));
      const far = R + 48 + 44 * (1 - near);
      const [dx, dy] = drift(i, t, 5 * (1 - near) + 0.6);
      // Its arms point to the germ.
      const face = a - Math.PI / 2 + 0.8 * (1 - near) * Math.sin(t + i);
      const [x, y] = [cx + far * Math.cos(a) + dx, cy + far * Math.sin(a) + dy];
      stamp(put, small, x, y, 'sea', face, 1, show);
      for (const [tx, ty] of tips) put(x + tx * Math.cos(face) - ty * Math.sin(face), y + tx * Math.sin(face) + ty * Math.cos(face), 1.4 * show, 'sea');
    }
  }));
  return sheet;
}

export function homeostasis(s: MoreOf<'homeostasis'>): Sheet {
  const sheet = new Sheet();
  const [colX, rowY, W] = [256, 164, 172];
  const chip = (x: number, y: number, words: string, sea: boolean) => {
    const all = wrap(words, W - 40, 15, 3, 620);
    const w = Math.max(110, ...all.map((l) => width(l, 15, 620) + 36));
    sheet.chip(x, y, w, all.length * 19 + 22, { r: 22, reach: 20, strong: sea ? 0.85 : 0.6, tone: sea ? 'sea' : 'ink' });
    sheet.lines(x, y, all, { size: 15, weight: 620, clear: false }, 1.27);
    return w;
  };
  // Above, what happens when there is too much; below, when there is too little.
  const loop = (steps: readonly string[], y: number, dir: 1 | -1) => {
    const n = steps.length;
    const x = (i: number) => dir * (n === 1 ? 0 : (i / (n - 1) - 0.5) * 2 * colX);
    const wide: number[] = [];
    steps.forEach((step, i) => sheet.part(() => {
      wide.push(chip(x(i), y, step, i > 0 && i < n - 1));
      if (i > 0) sheet.row([[x(i - 1) + dir * (wide[i - 1] / 2 + 26), y], [x(i) - dir * (wide[i] / 2 + 28), y]], { size: 0.56, tone: 'sea', arrow: true });
    }));
    const [first, last] = [x(0), x(n - 1)];
    const up = Math.sign(y);
    sheet.part(() => { sheet.row(curve([[first - dir * 20, up * 62], [first - dir * 44, up * 92], [first - dir * 30, up * 122]]), { size: 0.56, arrow: true }); sheet.row(curve([[last + dir * 30, up * 122], [last + dir * 44, up * 92], [last + dir * 20, up * 62]]), { size: 0.56, tone: 'sea', arrow: true }); });
  };
  // What is held steady: it is pushed up, comes back, falls too low, comes back.
  const [half, calm] = [212, 17];
  const wave = (k: number) => { const bump = (at: number, high: number) => { const q = (k - at) * 9; return q <= 0 ? 0 : high * q * Math.exp(1 - q) * Math.cos(Math.max(0, q - 1.6) * 0.5); }; return -bump(0.06, 46) + bump(0.54, 42); };
  const line = Array.from({ length: 161 }, (_, i): At => [-half + (i / 160) * 2 * half, wave(i / 160)]);
  sheet.part(() => { sheet.field([-half, -calm, half, calm], () => 0.3, 'soft'); sheet.text(-half - 14, -9, s.what, { size: 16, weight: 670, anchor: 'end' }); if (s.normal !== '') sheet.text(-half - 14, 11, s.normal, { size: 13, tone: 'soft', anchor: 'end' }); });
  loop(s.high, -rowY, 1);
  sheet.part(() => {
    sheet.row(line, { size: 0.5, every: 6.6 });
    const at = along(line);
    const all = longOf(line);
    const [l, t0, r, b] = boxOf(line, 8);
    sheet.live([l, t0, r, b], (t, put) => { const k = ((t + 0.8) % 9) / 8.6; for (let j = 0; j < 12; j++) { const q = k - (j * 6) / all; if (q > 0 && k < 1.02) put(...at(q), 1.9 - j * 0.12, 'sea'); } });
    sheet.text(half + 14, 0, 'normal', { size: 14, tone: 'soft', anchor: 'start' });
  });
  loop(s.low, rowY, -1);
  return sheet;
}
