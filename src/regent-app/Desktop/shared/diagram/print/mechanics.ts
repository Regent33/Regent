// Mechanics that moves as it would: forces on a body, a lever, a pendulum, a
// weight on a spring and a throw, each worked out from its numbers.
import type { MoreOf } from '../kinds';
import { number } from './lines';
import { type At, clamp, type Pen, Sheet } from './press';

const RAD = Math.PI / 180;
/** Three digits are enough on a board. */
export const about = (v: number): string => number(Number(v.toPrecision(3)));
/** Dots along a line, for what moves. */
const along = (pen: Pen, a: At, b: At, size: number, every = 8, tone: 'ink' | 'soft' | 'sea' = 'ink') => {
  const n = Math.max(1, Math.round(Math.hypot(b[0] - a[0], b[1] - a[1]) / every));
  for (let i = 0; i <= n; i++) pen(a[0] + ((b[0] - a[0]) * i) / n, a[1] + ((b[1] - a[1]) * i) / n, size, tone);
};
/** A ball of dots around a middle. */
export const ball = (pen: Pen, x: number, y: number, r: number, tone: 'ink' | 'soft' | 'sea' = 'ink', size = 0.9) => {
  pen(x, y, size, tone);
  for (let ring = 7.2; ring <= r; ring += 7.2) { const n = Math.round((2 * Math.PI * ring) / 7.6); for (let i = 0; i < n; i++) pen(x + ring * Math.cos((2 * Math.PI * i) / n), y + ring * Math.sin((2 * Math.PI * i) / n), size, tone); }
};
/** A period to look at: the real one, unless it is too quick or too slow to see. */
const pace = (seconds: number) => clamp(seconds, 0.9, 5);

export function forces(s: MoreOf<'forces'>): Sheet {
  const sheet = new Sheet();
  const [half, lean] = [46, -s.slope * RAD];
  const turn = (x: number, y: number): At => [x * Math.cos(lean) - y * Math.sin(lean), x * Math.sin(lean) + y * Math.cos(lean)];
  sheet.part(() => {
    sheet.row([turn(-190, half + 8), turn(190, half + 8)], { size: 0.62, tone: 'soft' });
    for (let i = -11; i <= 11; i++) { const [x, y] = turn(i * 17, half + 18); sheet.dot(x, y, 0.36, 'soft'); }
    for (let x = -half; x <= half; x += 8) for (let y = -half; y <= half; y += 8) { const [px, py] = turn(x, y); sheet.dot(px, py, 0.62); }
    if (s.body !== '') sheet.text(...turn(0, 0), s.body, { size: 17, weight: 650 });
    if (s.slope > 0) sheet.text(...turn(-166, half + 36), `${number(s.slope)}°`, { size: 15, tone: 'soft' });
  });
  const most = Math.max(...s.forces.map((f) => f.size), 1e-9);
  const [sx, sy] = [s.forces.reduce((a, f) => a + f.size * Math.cos(f.angle * RAD), 0), s.forces.reduce((a, f) => a + f.size * Math.sin(f.angle * RAD), 0)];
  s.forces.forEach((f, i) => sheet.part(() => {
    const [c, z] = [Math.cos(f.angle * RAD), -Math.sin(f.angle * RAD)];
    const from = half * 1.06 / Math.max(Math.abs(c), Math.abs(z));
    const long = 48 + 112 * (f.size / most);
    sheet.row([[c * from, z * from], [c * (from + long), z * (from + long)]], { size: 0.92, tone: i === 0 ? 'sea' : 'ink', arrow: true });
    const [x, y] = [c * (from + long + 20), z * (from + long + 22)];
    const anchor = c > 0.35 ? 'start' : c < -0.35 ? 'end' : 'middle';
    sheet.text(x, y - 9 + (z > 0.35 ? 9 : 0), f.name, { size: 17, weight: 640, anchor });
    sheet.text(x, y + 11 + (z > 0.35 ? 9 : 0), `${number(f.size)} ${s.unit}`, { size: 14, tone: 'soft', anchor });
  }));
  const net = Math.hypot(sx, sy);
  sheet.part(() => sheet.text(0, 288, net < most * 0.01 ? 'The forces cancel out: it stays as it is' : `Together ${about(net)} ${s.unit}, ${way(sx, sy)}`, { size: 18, weight: 620 }));
  return sheet;
}
const way = (x: number, y: number) => {
  const a = Math.round(((Math.atan2(y, x) / RAD + 360) % 360) / 45) % 8;
  return ['to the right', 'up and right', 'up', 'up and left', 'to the left', 'down and left', 'down', 'down and right'][a];
};

export function pendulum(s: MoreOf<'pendulum'>): Sheet {
  const sheet = new Sheet();
  const [L, A] = [250, s.angle * RAD];
  const T = 2 * Math.PI * Math.sqrt(s.length / s.gravity);
  const bob = (a: number): At => [L * Math.sin(a), L * Math.cos(a)];
  sheet.part(() => {
    sheet.row([[-70, 0], [70, 0]], { size: 0.8 });
    for (let i = -4; i <= 4; i++) sheet.dot(i * 16, -10, 0.36, 'soft');
    sheet.row(Array.from({ length: 41 }, (_, i) => bob(-A + (2 * A * i) / 40)), { size: 0.26, tone: 'soft' });
    sheet.row([[0, 12], [0, L + 30]], { size: 0.2, tone: 'soft' });
  });
  sheet.part(() => {
    sheet.live([-L * Math.sin(A) - 34, 0, L * Math.sin(A) + 34, L + 34], (t, pen) => {
      const [x, y] = bob(A * Math.cos((2 * Math.PI * t) / pace(T)));
      along(pen, [0, 4], [x * 0.92, y * 0.92], 0.4, 9);
      ball(pen, x, y, 23, 'sea', 0.94);
    });
  });
  const x = L * Math.sin(A) + 70;
  [['Length', `${number(s.length)} m`], ['There and back', `${about(T)} s`]].forEach(([name, value], i) => sheet.part(() => {
    sheet.text(x, 92 + i * 74, name, { size: 15, tone: 'soft', anchor: 'start' });
    sheet.text(x, 118 + i * 74, value, { size: 25, weight: 670, anchor: 'start' });
  }));
  return sheet;
}

export function spring(s: MoreOf<'spring'>): Sheet {
  const sheet = new Sheet();
  const T = 2 * Math.PI * Math.sqrt(s.mass / s.stiffness);
  const [rest, swing] = [176, 46];
  sheet.part(() => {
    sheet.row([[-80, 0], [80, 0]], { size: 0.8 });
    sheet.row([[-104, rest + 34], [104, rest + 34]], { size: 0.22, tone: 'soft' });
  });
  sheet.part(() => sheet.live([-60, 0, 60, rest + swing + 78], (t, pen) => {
    const y = rest + swing * Math.cos((2 * Math.PI * t) / pace(T));
    let last: At = [0, 4];
    for (let i = 1; i <= 15; i++) {
      const p: At = [i === 15 ? 0 : i % 2 === 0 ? -24 : 24, 4 + ((y - 8) * i) / 15];
      along(pen, last, p, 0.44, 7);
      last = p;
    }
    for (let a = -32; a <= 32; a += 8) for (let b = 0; b <= 56; b += 8) pen(a, y + b + 6, 0.92, 'sea');
  }));
  [['Weight', `${number(s.mass)} kg`], ['Stiffness', `${number(s.stiffness)} N/m`], ['Down and up', `${about(T)} s`]].forEach(([name, value], i) => sheet.part(() => {
    sheet.text(136, 42 + i * 74, name, { size: 15, tone: 'soft', anchor: 'start' });
    sheet.text(136, 68 + i * 74, value, { size: 25, weight: 670, anchor: 'start' });
  }));
  return sheet;
}

export function thrown(s: MoreOf<'throw'>): Sheet {
  const sheet = new Sheet();
  const [vx, vy] = [s.speed * Math.cos(s.angle * RAD), s.speed * Math.sin(s.angle * RAD)];
  const time = (vy + Math.sqrt(vy * vy + 2 * s.gravity * s.height)) / s.gravity || 1e-6;
  const [far, high] = [vx * time, s.height + (vy * vy) / (2 * s.gravity)];
  const k = Math.min(560 / Math.max(far, 1e-9), 300 / Math.max(high, 1e-9));
  const at = (t: number): At => [vx * t * k, -(s.height + vy * t - (s.gravity * t * t) / 2) * k];
  const path = Array.from({ length: 81 }, (_, i) => at((time * i) / 80));
  sheet.part(() => {
    sheet.row([[-26, 8], [Math.max(far * k, 120) + 40, 8]], { size: 0.62, tone: 'soft' });
    if (s.height > 0) sheet.row([[0, 4], [0, -s.height * k + 6]], { size: 0.4, tone: 'soft' });
  });
  sheet.part(() => sheet.row(path, { size: 0.42, tone: 'sea' }));
  sheet.part(() => {
    const [x, y] = at(vy / s.gravity);
    sheet.row([[x, 0], [x, y + 14]], { size: 0.24, tone: 'soft' });
    sheet.text(x, y - 34, `${about(high)} m high`, { size: 17, weight: 630 });
  });
  sheet.part(() => {
    sheet.text(Math.max(far * k, 60) / 2, 40, `${about(far)} m far, ${about(time)} s in the air`, { size: 18, weight: 630 });
    sheet.text(Math.max(far * k, 60) / 2, 66, `${number(s.speed)} m/s at ${number(s.angle)}°, without air`, { size: 15, tone: 'soft' });
  });
  sheet.part(() => sheet.live([-16, -high * k - 16, far * k + 16, 16], (t, pen) => { const run = clamp(time, 1.2, 4); const [x, y] = at(Math.min(1, (t % (run + 0.7)) / run) * time); ball(pen, x, y, 15); }));
  return sheet;
}

export function lever(s: MoreOf<'lever'>): Sheet {
  const sheet = new Sheet();
  const far = Math.max(s.left.distance, s.right.distance);
  const [l, r] = [(s.left.distance / far) * 236, (s.right.distance / far) * 236];
  const [ml, mr] = [s.left.weight * s.left.distance, s.right.weight * s.right.distance];
  const tilt = Math.abs(ml - mr) < Math.max(ml, mr) * 0.01 ? 0 : clamp((mr - ml) / Math.max(ml, mr), -1, 1) * 0.2;
  const on = (x: number, y = 0): At => [x * Math.cos(tilt) - y * Math.sin(tilt), x * Math.sin(tilt) + y * Math.cos(tilt)];
  const most = Math.max(s.left.weight, s.right.weight, 1e-9);
  sheet.part(() => {
    sheet.row([on(-270), on(270)], { size: 0.95, every: 7 });
    for (let j = 0; j < 9; j++) for (let i = -j; i <= j; i += 2) sheet.dot(i * 4.2, 12 + j * 8, 0.8);
  });
  ([[s.left, -l, ml >= mr], [s.right, r, mr > ml]] as const).forEach(([side, x, heavy]) => sheet.part(() => {
    const big = 26 + 34 * Math.sqrt(side.weight / most);
    for (let a = -big / 2; a <= big / 2; a += 8) for (let b = 10; b <= big + 10; b += 8) { const [px, py] = on(x + a, -b); sheet.dot(px, py, 0.88, heavy ? 'sea' : 'ink'); }
    const [tx, ty] = on(x, -big - 34);
    sheet.text(tx, ty - 12, side.name, { size: 17, weight: 640 });
    sheet.text(tx, ty + 9, `${number(side.weight)} ${s.unit}`, { size: 14, tone: 'soft' });
    sheet.row([[x, 100], [Math.sign(x) * 12, 100]], { size: 0.26, tone: 'soft', arrow: false, flow: true });
    sheet.text(x / 2, 120, `${number(side.distance)} m`, { size: 15, tone: 'soft' });
  }));
  sheet.part(() => sheet.text(0, 164, tilt === 0 ? `In balance: ${about(ml)} on both sides` : `${tilt > 0 ? s.right.name : s.left.name} wins: ${about(Math.max(ml, mr))} against ${about(Math.min(ml, mr))}`, { size: 18, weight: 630 }));
  return sheet;
}
