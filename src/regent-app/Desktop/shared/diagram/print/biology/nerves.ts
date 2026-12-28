// How a signal travels: along a nerve cell, over the gap to the next, as a
// voltage in time, and from a burnt finger to the arm that pulls away.
import type { MoreOf } from '../../kinds';
import { frame } from '../axes';
import { number, outside } from '../lines';
import { type At, clamp, Sheet, type Tone } from '../press';
import { along, beads, blob, body, type Box, branches, curve, cut, drift, during, edge, type Far, grains, melt, mix, noise, onto, oval, ring, round, stamp, TAU, tube } from './shapes';
import { meant, type Named, note, pin, tags } from './tags';

export function nerve(s: MoreOf<'nerve'>): Sheet {
  const sheet = new Sheet();
  const lit = meant(s.mark, ['Dendrites', 'Cell body', 'Nucleus', 'Axon', 'Myelin', 'Gap', 'Endings'], 'Myelin');
  const tone = (n: string, other: Tone = 'ink'): Tone => (n === lit ? 'sea' : other);
  const [cx, cy] = [-226, 0];
  const arms = [2.5, 3.25, 3.95, 4.75, 1.6].map((a, i) => ({ a, from: [cx + 40 * Math.cos(a), cy + 38 * Math.sin(a)] as At, seed: i }));
  sheet.part(() => { for (const { a, from, seed } of arms) for (const { line, level } of branches(from, a, 40, 4, 0.52, 0.72, seed + 3)) sheet.row(line, { size: 0.94 - level * 0.2, every: 6.6, tone: tone('Dendrites') }); pin(sheet, s, 'Dendrites', 'pick signals up', [-300, 172], [-290, 60], { lit: lit === 'Dendrites' }); });
  const soma = melt(26, oval(cx, cy, 40, 38), ...arms.map(({ a }) => tube([[cx, cy], [cx + 52 * Math.cos(a), cy + 50 * Math.sin(a)]], 5)), tube([[cx, cy], [cx + 62, cy]], 6));
  sheet.part(() => { body(sheet, cut(soma, oval(cx, cy, 20)), [cx - 62, cy - 62, cx + 60, cy + 62], { rim: 0.86, fill: 0.34, tone: tone('Cell body') }); pin(sheet, s, 'Cell body', '', [-146, -112], [cx + 25, cy - 30], { lit: lit === 'Cell body' }); });
  sheet.part(() => { stamp(onto(sheet), round(13, 0.95, 6.5), cx, cy, tone('Nucleus')); pin(sheet, s, 'Nucleus', '', [-142, 100], [cx + 9, cy + 9], { lit: lit === 'Nucleus' }); });
  const [from, to, wrapped, gap] = [cx + 62, 226, 68, 16];
  const sleeves = Array.from({ length: 4 }, (_, i) => from + 26 + i * (wrapped + gap));
  sheet.part(() => { for (const d of [-5, 5]) sheet.row([[from, d], [to, d]], { size: 0.5, tone: tone('Axon') }); pin(sheet, s, 'Axon', 'the long line', [204, 96], [209, 5], { lit: lit === 'Axon', wide: 100 }); });
  sleeves.forEach((x, i) => sheet.part(() => {
    const sleeve: Far = (px, py) => outside(px, py, x + wrapped / 2, 0, wrapped, 40, 15);
    body(sheet, cut(sleeve, (_px, py) => Math.abs(py) - 9), [x - 4, -24, x + wrapped + 4, 24], { rim: 0.86, every: 6.8, tone: tone('Myelin') });
    if (i === 1) pin(sheet, s, 'Myelin', 'a sleeve of fat that makes it fast', [x + wrapped / 2, 82], [x + wrapped / 2, 19], { lit: lit === 'Myelin', wide: 124 });
    if (i === 2) pin(sheet, s, 'Gap', 'the signal jumps from gap to gap', [x + wrapped + gap / 2, -96], [x + wrapped + gap / 2, -5], { lit: lit === 'Gap', wide: 118 });
  }));
  const ends = [-0.72, -0.24, 0.24, 0.72].map((a): At[] => [[to, 0], [to + 34 * Math.cos(a), 34 * Math.sin(a) * 1.5], [to + 78, Math.sin(a) * 118]]);
  sheet.part(() => { for (const e of ends) { sheet.row(curve(e), { size: 0.66, tone: tone('Endings') }); stamp(onto(sheet), round(8, 0.95, 6), ...e[2], tone('Endings')); } pin(sheet, s, 'Endings', 'pass it on', [288, 128], [to + 78, 84], { lit: lit === 'Endings', wide: 100 }); });
  sheet.part(() => sheet.live([-320, -90, 318, 90], (t, put) => {
    const k = (t + 0.9) % 3;
    // In over the arms, then in jumps, then out over all endings at once.
    for (const { from: f, a } of arms) for (let j = 0; j < 4; j++) { const q = 1 - (k - j * 0.05) / 0.6; if (q > 0 && q < 1) put(f[0] + Math.cos(a) * 70 * q, f[1] + Math.sin(a) * 70 * q, 1.4 - j * 0.25, 'sea'); }
    const jump = (k - 0.65) / 0.24;
    if (jump > 0 && jump < 6) { const spots = [from + 10, ...sleeves.map((x) => x + wrapped + gap / 2), to + 6]; const i = Math.min(spots.length - 1, Math.floor(jump)); const next = Math.min(spots.length - 1, i + 1); const [x] = mix([spots[i], 0], [spots[next], 0], during(jump % 1, 0.55, 1)); for (let j = 0; j < 9; j++) { const a = (j / 9) * TAU; put(x + 9 * Math.cos(a), 9 * Math.sin(a), 1.05, 'sea'); } put(x, 0, 2, 'sea'); }
    for (const e of ends) for (let j = 0; j < 4; j++) { const q = (k - 1.98 - j * 0.045) / 0.5; if (q > 0 && q < 1) { const [x, y] = q < 0.5 ? mix(e[0], e[1], q * 2) : mix(e[1], e[2], q * 2 - 1); put(x, y, 1.4 - j * 0.25, 'sea'); } }
  }));
  return sheet;
}

export function synapse(s: MoreOf<'synapse'>): Sheet {
  const sheet = new Sheet();
  const knob = blob(curve([[-26, -204], [-28, -150], [-92, -112], [-128, -50], [-112, 0], [-52, 18], [0, 20], [52, 18], [112, 0], [128, -50], [92, -112], [28, -150], [26, -204]], true));
  const next: Far = (x, y) => 62 + (x * x) / 900 - y;
  const seats = [-88, -44, 0, 44, 88];
  // Some messengers open a door for ions; these work through a helper inside the cell instead.
  const doors = !/dopamin|adrenal|epineph|histamin|endorph|oxytoc/i.test(s.transmitter);
  const names: Named[] = [
    { name: 'Axon ending', at: [-122, -70], side: 'left' }, { name: 'Vesicle', at: [-74, -40], side: 'left', more: `a bubble full of ${s.transmitter.toLowerCase()}` }, { name: 'Gap', at: [-108, 36], side: 'left', more: 'far thinner than a hair' },
    { name: 'Mitochondrion', at: [62, -92], side: 'right' }, { name: s.transmitter, at: [52, 38], side: 'right', more: 'carries the signal over' }, { name: 'Receptor', at: [96, 62], side: 'right', more: doors ? 'opens when it fits' : 'wakes a helper inside' }, { name: 'Next cell', at: [130, 116], side: 'right' },
  ];
  const { tag, tone } = tags(sheet, s, names, { left: -188, right: 188, top: -96, bottom: 126, wide: 132 }, s.transmitter);
  sheet.part(() => { body(sheet, knob, [-140, -196, 140, 30], { rim: 0.92, every: 8, fill: 0.16, tone: tone('Axon ending'), inner: 'soft' }); tag('Axon ending'); });
  sheet.part(() => { body(sheet, next, [-160, 50, 160, 168], { rim: 0, fill: (d, x) => 0.5 * Math.max(0, 1 - d / 100) * clamp((168 - Math.abs(x)) / 50), pad: 14, tone: tone('Next cell'), inner: tone('Next cell', 'soft') }); for (const [x, y] of beads(Array.from({ length: 41 }, (_, i): At => [-164 + i * 8.2, 62 + (-164 + i * 8.2) ** 2 / 900]), 1, 8)) if (seats.every((c) => Math.abs(c - x) > 13)) sheet.dot(x, y, 0.92, tone('Next cell')); tag('Next cell'); });
  sheet.part(() => { stamp(onto(sheet), [...beads(ring(0, 0, 30, 14), 0.66, 6.4), ...beads([[-19, 4], [-13, -6], [-6, 6], [1, -7], [8, 6], [15, -4]], 0.42, 5)], 44, -100, tone('Mitochondrion'), 0.2); tag('Mitochondrion'); });
  const bubble = beads(ring(0, 0, 14), 0.72, 6);
  const still: At[] = [[-40, -112], [-72, -72], [-20, -76], [-88, -34], [38, -58], [80, -56], [84, -22]];
  const load = [[0, 0], [5, 3], [-5, 3], [0, -6]] as const;
  sheet.part(() => { tag('Vesicle'); sheet.live([-120, -130, 120, 0], (t, put) => still.forEach(([x, y], i) => { const [dx, dy] = drift(i, t, 2.4); stamp(put, bubble, x + dx, y + dy, tone('Vesicle')); for (const [a, b] of load) put(x + dx + a, y + dy + b, 0.72, tone(s.transmitter)); })); });
  const open = (t: number) => during(t % 5, 2, 2.4) * (1 - during(t % 5, 3.9, 4.5));
  const ajar = doors ? 5.4 : 0;
  sheet.part(() => { sheet.live([-110, 40, 110, 104], (t, put) => { const o = open(t + 1.9); for (const c of seats) for (const side of [-1, 1]) for (let j = 0; j < 5; j++) put(c + side * (3.2 + ajar * o + (j === 0 ? 3 : 0)), 50 + (c * c) / 900 + j * 6.6, 0.95, tone('Receptor')); }); tag('Receptor'); });
  sheet.part(() => tag('Gap'));
  sheet.part(() => {
    sheet.live([-120, -60, 120, 150], (t, put) => {
      // Three bubbles melt into the wall, their load drifts over and docks; then ions go in.
      const k = (t + 1.9) % 5;
      const down = during(k, 0, 0.9);
      const burst = during(k, 0.9, 1.3);
      const over = during(k, 1.1, 2.1);
      const gone = during(k, 3.7, 4.4);
      [-44, 0, 44].forEach((c, i) => {
        const y = -40 + 44 * down;
        const wide = 14 + 12 * burst;
        for (const [bx, by] of ring(0, 0, wide, 14 * (1 - 0.6 * burst), 0, 0, TAU, 14)) if (!(burst > 0.3 && by > 0)) put(c + bx, y + by, 0.8 * (1 - during(k, 1.6, 2.2)), 'ink');
        for (let j = 0; j < 9; j++) { const [a, b]: At = [c + (noise(i * 9 + j, 1) - 0.5) * 15, y + (noise(i * 9 + j, 2) - 0.5) * 15]; const seat = seats[(i + 1 + (j % 3) - 1) % 5]; const goal: At = [seat + (noise(j, 3) - 0.5) * 12, 40 + noise(j, 6 + i) * 8]; const [dx, dy] = drift(i * 9 + j, t, 3 * over); const [x, yy] = mix([a, b], goal, over); put(x + dx, yy + dy, 1.15 * (1 - gone), tone(s.transmitter)); }
      });
      const flow = open(t + 1.9);
      if (doors) for (const c of seats) for (let j = 0; j < 3; j++) { const q = (((t * 0.9 + j / 3 + c) % 1) + 1) % 1; put(c, 46 + (c * c) / 900 + 62 * q, flow, 'ink'); }
      // The helper leaves the receptor on the inner side and passes the message on.
      else for (const c of seats) { const q = during(k, 2.2, 4); const [dx, dy] = drift(c, t, 5 * q); for (const a of [-4, 0, 4]) put(c + 12 * q + a + dx, 88 + (c * c) / 900 + 34 * q + (a === 0 ? -4 : 0) + dy, 1.2 * flow, 'ink'); }
    });
    tag(s.transmitter);
  });
  return sheet;
}

export function actionpotential(s: MoreOf<'actionpotential'>): Sheet {
  const sheet = new Sheet();
  const [rest, gate, top] = [s.rest, Math.max(s.threshold, s.rest + 1), Math.max(s.peak, s.threshold + 5)];
  const low = rest - 10;
  /** The voltage in time: a small push, a steep rise, back down, a little too far. */
  const volts = (t: number): number => {
    if (t < 1) return rest;
    if (t < 1.4) return rest + (gate - rest) * during(t, 0.85, 1.44);
    if (t < 1.85) return gate + (top - gate) * Math.sin((during(t, 1.3, 1.86) * Math.PI) / 2) ** 1.4;
    if (t < 2.8) return top + (low - top) * during(t, 1.8, 2.8);
    return low + (rest - low) * during(t, 2.8, 4.3);
  };
  const f = frame(sheet, [0, 5], [Math.floor((low - 8) / 10) * 10, Math.ceil((top + 6) / 10) * 10], { w: 560, h: 280, xName: 'milliseconds', yName: 'millivolts' });
  const line = Array.from({ length: 251 }, (_, i): At => [f.x(i / 50), f.y(volts(i / 50))]);
  sheet.part(() => { sheet.row([[0, f.y(gate)], [560, f.y(gate)]], { size: 0.34, tone: 'soft', every: 10 }); sheet.text(572, f.y(gate), `Threshold ${number(gate)}`, { size: 14, tone: 'soft', anchor: 'start' }); });
  sheet.part(() => sheet.row(line, { size: 0.86, every: 7 }));
  /** Beside the peak, but below the numbers along the axis. */
  const aside = Math.max(f.y(Math.max(gate, -55) * 0.42), f.y(0) + 40);
  const says: readonly (readonly [string, string, number, number, 'start' | 'middle' | 'end'])[] = [['Sodium flows in', 'the inside gets positive', f.x(1.42) - 16, aside, 'end'], ['Potassium flows out', 'and takes the charge along', f.x(2.4) + 20, aside, 'start'], ['Rest', '', f.x(0.55), f.y(rest) + (rest > 0 ? -22 : 20), 'middle'], ['Too low for a moment', '', f.x(3.3), f.y(low) + 20, 'middle']];
  for (const [name, more, x, y, anchor] of says) sheet.part(() => { sheet.text(x, y, name, { size: 16, weight: 640, anchor }); if (more !== '') note(sheet, x, y + 20, more, 170, { size: 13, anchor }); });
  sheet.part(() => sheet.text(f.x(1.85), f.y(top) - 18, `${top > 0 ? '+' : ''}${number(top)}`, { size: 17, weight: 670 }));
  // Under it the skin of the nerve, with a door for each of the two.
  const y = 384;
  sheet.part(() => {
    for (let x = 10; x <= 550; x += 14) if (Math.abs(x - 190) > 26 && Math.abs(x - 370) > 26) for (const d of [-9, 9]) sheet.dot(x, y + d, 1.35, 'soft');
    sheet.text(8, y - 34, 'outside', { size: 13, tone: 'soft', anchor: 'start' }); sheet.text(8, y + 34, 'inside', { size: 13, tone: 'soft', anchor: 'start' });
    sheet.text(190 + 40, y - 34, 'Sodium', { size: 14, weight: 620, anchor: 'start' }); sheet.text(370 + 40, y - 34, 'Potassium', { size: 14, weight: 620, anchor: 'start' });
  });
  sheet.part(() => sheet.live([-6, f.y(top) - 8, 566, y + 52], (t, put) => {
    const at = ((t + 1.05) * 0.9) % 5.6;
    if (at < 5) { const v: At = [f.x(at), f.y(volts(at))]; for (let j = 0; j < 14; j++) { const q = Math.max(0, at - j * 0.026); put(f.x(q), f.y(volts(q)), 1.7 - j * 0.07, 'sea'); } put(...v, 2.4, 'sea'); }
    const [a, b] = [during(at, 1.3, 1.42) * (1 - during(at, 1.85, 2.05)), during(at, 1.85, 2.05) * (1 - during(at, 3, 3.5))];
    for (const [x, o, down, tone] of [[190, a, 1, 'sea'], [370, b, -1, 'ink']] as const) {
      for (const side of [-1, 1]) for (let j = -2; j <= 2; j++) put(x + side * (5 + 7 * o), y + j * 7, 1.05, 'ink');
      for (let j = 0; j < 7; j++) { const q = (t * 1.1 + j / 7) % 1; put(x + (noise(j, 2) - 0.5) * 12, y + down * (q * 84 - 42), 1.5 * o * during(q, 0, 0.15) * (1 - during(q, 0.85, 1)), tone); }
      for (let j = 0; j < 6; j++) { const [dx, dy] = drift(j + x, t, 3); put(x - 24 + j * 9.6 + dx, y - down * (30 + 9 * noise(j, x)) + dy, 1.4, tone); }
    }
  }));
  return sheet;
}

export function reflex(s: MoreOf<'reflex'>): Sheet {
  const sheet = new Sheet();
  const box: Box = [-310, -48, 20, 110];
  const arm = melt(7, tube(curve([[-287, 44], [-272, 18], [-240, 2]]), 8.4), tube([[-236, 6], [-206, 4]], 21), tube([[-240, 20], [-250, 34]], 8.6), tube([[-222, 24], [-231, 40]], 8.8), tube([[-204, 26], [-212, 40]], 8.4), tube(curve([[-214, -10], [-232, -24], [-256, -24]]), 7.6), tube([[-200, 6], [-90, 22], [20, 30]], (k) => 18 + 14 * k));
  const hand = [...edge(arm, box).flatMap((l) => beads(l, 0.86, 7.4)).filter(([x]) => x < 14), ...grains(arm, box, 0.2, 8)];
  const pivot: At = [40, 30];
  const LOOP = 4.6;
  const lift = (t: number) => during((t + 1.1) % LOOP, 2.7, 2.95) * (1 - during((t + 1.1) % LOOP, 3.6, 4.4));
  const turned = ([x, y]: At, a: number): At => [pivot[0] + (x - pivot[0]) * Math.cos(a) - (y - pivot[1]) * Math.sin(a), pivot[1] + (x - pivot[0]) * Math.sin(a) + (y - pivot[1]) * Math.cos(a)];
  sheet.part(() => {
    sheet.live([-318, -60, 28, 86], (t, put) => { const a = 0.13 * lift(t); for (const [x, y, size] of hand) put(...turned([x, y], a), size, size < 0.3 ? 'soft' : 'ink'); });
  });
  sheet.part(() => {
    for (const x of [-298, -290.5, -283, -275.5]) for (let y = 108; y <= 160; y += 7.5) sheet.dot(x, y, 0.8);
    sheet.live([-314, 56, -260, 108], (t, put) => { for (let i = 0; i < 26; i++) { const k = (noise(i, 1) + t * 0.8) % 1; const wide = 11 * Math.sin(Math.PI * Math.min(1, k * 0.8 + 0.2)); put(-287 + (noise(i, 2) - 0.5) * 2 * wide + 2 * Math.sin(t * 7 + k * 5) * k, 102 - 40 * k, 1.4 * (1 - 0.7 * k), 'sea'); } });
    sheet.text(-287, 180, 'Heat', { size: 15, weight: 640 });
  });
  const cord = blob(curve([[232, -84], [292, -70], [316, -8], [290, 58], [232, 74], [174, 58], [148, -8], [172, -70]], true));
  const horns = melt(12, tube([[196, -42], [206, -8], [194, 30]], (k) => 9 + 6 * k), tube([[268, -42], [258, -8], [270, 30]], (k) => 9 + 6 * k), tube([[206, -6], [258, -6]], 8));
  sheet.part(() => { body(sheet, cut(cord, (x, y) => horns(x, y) - 6), [140, -92, 324, 82], { rim: 0.9, every: 8, fill: 0.2, inner: 'soft' }); body(sheet, horns, [170, -70, 300, 60], { rim: 0.4, fill: 0.66 }); sheet.text(232, 106, '3  Spinal cord', { size: 16, weight: 660 }); if (s.labels) note(sheet, 232, 127, 'answers at once, before the brain knows', 176); });
  const inn = curve([[-286, 42], [-271, 18], [-236, 2], [-150, 4], [-40, 4], [30, -40], [110, -78], [160, -66], [196, -36]]);
  const out = curve([[196, 30], [150, 62], [90, 74], [30, 60], [-30, 36], [-84, 28]]);
  sheet.part(() => { sheet.row(inn, { size: 0.56, tone: 'sea' }); stamp(onto(sheet), round(10, 0.9, 6), 108, -77, 'sea'); sheet.dot(-287, 42, 1.9, 'sea'); sheet.text(20, -88, '2  Sensory nerve', { size: 16, weight: 660 }); if (s.labels) sheet.text(20, -67, 'reports it', { size: 13, tone: 'soft' }); sheet.text(-300, -72, '1  Skin', { size: 16, weight: 660, anchor: 'start' }); if (s.labels) sheet.text(-300, -52, 'feels the heat', { size: 13, tone: 'soft', anchor: 'start' }); });
  sheet.part(() => { sheet.row([[196, -36], [188, -4], [196, 30]], { size: 0.62, tone: 'sea', every: 6 }); });
  sheet.part(() => { sheet.row(out, { size: 0.56 }); sheet.text(74, 106, '4  Motor nerve', { size: 16, weight: 660 }); if (s.labels) sheet.text(74, 127, 'gives the order', { size: 13, tone: 'soft' }); });
  const meat = beads(ring(0, 0, 54, 13), 0.8, 6.6);
  sheet.part(() => {
    sheet.live([-170, -14, -26, 62], (t, put) => { const k = lift(t); const [x, y] = turned([-98, 22], 0.13 * k); for (const [gx, gy, size] of meat) put(x + gx * (1 - 0.16 * k), y + gy * (1 + 0.5 * k), size, 'ink'); for (const d of [-5, 0, 5]) for (let i = -5; i <= 5; i++) put(x + i * 7.4 * (1 - 0.16 * k), y + d * (1 + 0.5 * k) * (1 - (i * i) / 40), 0.6, 'ink'); });
    sheet.text(-98, 106, '5  Muscle', { size: 16, weight: 660 }); if (s.labels) sheet.text(-98, 127, 'pulls the hand away', { size: 13, tone: 'soft' });
  });
  const whole = along([...inn, [188, -4], ...out]);
  sheet.part(() => sheet.live([-300, -90, 210, 86], (t, put) => { const k = ((t + 1.1) % LOOP) / 2.7; for (let j = 0; j < 9; j++) { const q = k - j * 0.011; if (q > 0 && q < 1) put(...whole(q), 1.9 - j * 0.14, 'sea'); } }));
  return sheet;
}
