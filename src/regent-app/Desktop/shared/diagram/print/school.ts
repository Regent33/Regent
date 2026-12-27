// School maths you can see: matrices, vectors, sine and cosine on their circle,
// hundreds, tens and ones, rows times columns, polygons and chances.
import type { MoreOf } from '../kinds';
import type { Branch } from '../read';
import { niceStep } from '../figureLayout';
import { bezier, number, width, wrap } from './lines';
import { type At, clamp, Sheet } from './press';

const TAU = 2 * Math.PI;

export function matrix(s: MoreOf<'matrix'>): Sheet {
  const sheet = new Sheet();
  let x = 0;
  s.matrices.forEach((rows, i) => sheet.part(() => {
    const op = i > 0 ? (s.ops[i - 1] ?? (i === s.matrices.length - 1 ? '=' : '·')) : '';
    if (op !== '') { sheet.text(x + 24, 0, op, { size: 30, weight: 620 }); x += 48; }
    const cols = Math.max(...rows.map((r) => r.length));
    const w = Array.from({ length: cols }, (_, c) => Math.max(...rows.map((r) => width(r[c] ?? '', 21, 600))) + 30);
    const [W, H, last] = [w.reduce((a, b) => a + b, 0) + 14, rows.length * 42 + 6, i === s.matrices.length - 1 && i > 0];
    for (const side of [0, 1]) {
      const [edge, turn] = [x + side * W, side === 0 ? 12 : -12];
      sheet.row([[edge + turn, -H / 2], [edge, -H / 2], [edge, H / 2], [edge + turn, H / 2]], { size: 0.5, every: 7, tone: last ? 'sea' : 'ink' });
    }
    rows.forEach((r, j) => {
      let at = x + 7;
      for (let c = 0; c < cols; c++) { sheet.text(at + w[c] / 2, (j - (rows.length - 1) / 2) * 42, r[c] ?? '', { size: 21, weight: 600 }); at += w[c]; }
    });
    if (s.names[i] !== undefined) sheet.text(x + W / 2, H / 2 + 28, s.names[i], { size: 17, tone: 'soft', italic: s.names[i].length === 1 });
    x += W + 14;
  }));
  return sheet;
}

/** Arrows from one point, and with `sum` where they lead together. */
export function vectors(s: MoreOf<'vectors'>): Sheet {
  const sheet = new Sheet();
  const total = s.vectors.reduce((a, v) => ({ x: a.x + v.x, y: a.y + v.y }), { x: 0, y: 0 });
  const [xs, ys] = [[0, ...s.vectors.map((v) => v.x), ...(s.sum ? [total.x] : [])], [0, ...s.vectors.map((v) => v.y), ...(s.sum ? [total.y] : [])]];
  const [x0, x1, y0, y1] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
  const k = Math.min(440 / (x1 - x0 || 1), 320 / (y1 - y0 || 1), 160);
  const at = (x: number, y: number): At => [x * k, -y * k];
  sheet.part(() => {
    const step = niceStep(Math.max(x1 - x0, y1 - y0), 6);
    sheet.row([at(x0 - step * 0.5, 0), at(x1 + step * 0.6, 0)], { size: 0.24, tone: 'soft', arrow: true, flow: false });
    sheet.row([at(0, y0 - step * 0.5), at(0, y1 + step * 0.6)], { size: 0.24, tone: 'soft', arrow: true, flow: false });
    for (let v = Math.ceil(x0 / step) * step; v <= x1 + 1e-9; v += step) if (Math.abs(v) > step / 2) sheet.text(v * k, 19, number(v), { size: 13, tone: 'soft' });
    for (let v = Math.ceil(y0 / step) * step; v <= y1 + 1e-9; v += step) if (Math.abs(v) > step / 2) sheet.text(-14, -v * k, number(v), { size: 13, tone: 'soft', anchor: 'end' });
  });
  const arrow = (from: At, to: At, name: string, tone: 'ink' | 'sea', size: number) => {
    sheet.row([from, to], { size, tone, arrow: true });
    const [dx, dy] = [to[0] - from[0], to[1] - from[1]];
    const l = Math.hypot(dx, dy) || 1;
    if (name !== '') sheet.text((from[0] + to[0]) / 2 - (dy / l) * -20, (from[1] + to[1]) / 2 + (dx / l) * -20, name, { size: 19, weight: 650, italic: name.length === 1 });
  };
  s.vectors.forEach((v) => sheet.part(() => arrow([0, 0], at(v.x, v.y), v.name, 'ink', 0.86)));
  if (s.sum && s.vectors.length > 1) {
    sheet.part(() => {
      let [x, y] = [s.vectors[0].x, s.vectors[0].y];
      for (const v of s.vectors.slice(1)) { sheet.row([at(x, y), at(x + v.x, y + v.y)], { size: 0.32, tone: 'soft', arrow: true }); [x, y] = [x + v.x, y + v.y]; }
    });
    sheet.part(() => {
      sheet.row([[0, 0], at(total.x, total.y)], { size: 1, tone: 'sea', arrow: true });
      const end = at(total.x, total.y);
      sheet.text(end[0] + 14, end[1] - 14, `(${number(total.x)} | ${number(total.y)})`, { size: 17, weight: 640, anchor: 'start' });
    });
  }
  return sheet;
}

export function unitcircle({ angle }: MoreOf<'unitcircle'>): Sheet {
  const sheet = new Sheet();
  const [R, a] = [158, (angle / 360) * TAU];
  const [c, z] = [Math.cos(a), Math.sin(a)];
  const p: At = [R * c, -R * z];
  sheet.part(() => {
    for (let i = 0; i < 124; i++) sheet.dot(R * Math.cos((TAU * i) / 124), R * Math.sin((TAU * i) / 124), 0.5, 'soft');
    sheet.row([[-R - 24, 0], [R + 34, 0]], { size: 0.24, tone: 'soft', arrow: true, flow: false });
    sheet.row([[0, R + 24], [0, -R - 34]], { size: 0.24, tone: 'soft', arrow: true, flow: false });
  });
  sheet.part(() => {
    sheet.row(Array.from({ length: 50 }, (_, i): At => [46 * Math.cos((a * i) / 49), -46 * Math.sin((a * i) / 49)]), { size: 0.46, every: 6, flow: true });
    sheet.text(74 * Math.cos(a / 2), -74 * Math.sin(a / 2), `${number(angle)}°`, { size: 17, weight: 640 });
  });
  sheet.part(() => { sheet.row([[0, 0], p], { size: 0.8, every: 7 }); sheet.dot(p[0], p[1], 2); });
  sheet.part(() => { sheet.row([[p[0], 0], p], { size: 0.9, tone: 'sea', every: 7, flow: true }); });
  sheet.part(() => { sheet.row([[0, 0], [p[0], 0]], { size: 0.9, every: 7, flow: true }); });
  const exact = (v: number) => number(Math.round(v * 1e4) / 1e4).replace('-0', '0');
  [['sin', z, 'sea'], ['cos', c, 'ink'], ['tan', Math.abs(c) < 1e-9 ? undefined : z / c, 'soft']].forEach(([name, v, tone], i) => sheet.part(() => {
    const y = (i - 1) * 44;
    sheet.dot(R + 92, y, 1.6, tone as 'sea' | 'ink' | 'soft');
    sheet.text(R + 110, y, `${name} ${number(angle)}°`, { size: 18, weight: 620, anchor: 'start' });
    sheet.text(R + 232, y, v === undefined ? 'none' : exact(v as number), { size: 20, weight: 660, anchor: 'start' });
  }));
  return sheet;
}

export function placevalue(s: MoreOf<'placevalue'>): Sheet {
  const sheet = new Sheet();
  const n = Math.round(s.number);
  const all = [['Thousands', 1000], ['Hundreds', 100], ['Tens', 10], ['Ones', 1]] as const;
  let x = 0;
  for (const [name, unit] of all) {
    const count = Math.floor(n / unit) % 10;
    if (unit > n && unit > 1) continue;
    const [w, h, per] = { 1000: [104, 104, 3], 100: [88, 88, 3], 10: [16, 88, 5], 1: [16, 16, 3] }[unit];
    const cols = Math.max(1, Math.min(per, count));
    const wide = Math.max(cols * (w + 8), width(name, 16) + 14);
    sheet.part(() => {
      for (let i = 0; i < count; i++) {
        const [l, t] = [x + (i % per) * (w + 8), -Math.floor(i / per) * (h + 8) - h];
        if (unit === 1000) sheet.field([l + 10, t - 10, l + w - 6, t + h - 26], () => 0.4);
        sheet.field([l, t + (unit === 1000 ? 16 : 0), l + w - (unit === 1000 ? 24 : 8), t + h - 8], () => 0.92, unit === 1 ? 'sea' : 'ink');
      }
      sheet.text(x, 34, String(count), { size: 30, weight: 680, anchor: 'start' });
      sheet.text(x, 62, name, { size: 16, tone: 'soft', anchor: 'start' });
    });
    x += wide + 44;
  }
  sheet.part(() => sheet.text(0, 104, n.toLocaleString('en-US'), { size: 30, weight: 700, anchor: 'start' }));
  return sheet;
}

export function times(s: MoreOf<'times'>): Sheet {
  const sheet = new Sheet();
  const [rows, cols] = [Math.round(s.rows), Math.round(s.columns)];
  const step = cols > 12 ? 32 : 40;
  for (let j = 0; j < rows; j++) sheet.part(() => { for (let i = 0; i < cols; i++) for (let k = 0; k < 7; k++) sheet.dot(i * step + (k === 0 ? 0 : 7.6 * Math.cos((k * TAU) / 6)), j * step + (k === 0 ? 0 : 7.6 * Math.sin((k * TAU) / 6)), 0.9, j % 2 === 0 ? 'sea' : 'ink', i * step, cols * step); });
  sheet.part(() => {
    sheet.text(-34, ((rows - 1) * step) / 2, String(rows), { size: 24, weight: 660, anchor: 'end' });
    sheet.text(((cols - 1) * step) / 2, -38, String(cols), { size: 24, weight: 660 });
    sheet.text(((cols - 1) * step) / 2, rows * step + 26, `${rows} × ${cols} = ${rows * cols}`, { size: 28, weight: 670 });
  });
  return sheet;
}

export function polygon(s: MoreOf<'polygon'>): Sheet {
  const sheet = new Sheet();
  const [n, R] = [Math.round(s.sides), 164];
  const p = Array.from({ length: n }, (_, i): At => [R * Math.sin((TAU * (i + (n % 2 === 0 ? 0.5 : 0))) / n), -R * Math.cos((TAU * (i + (n % 2 === 0 ? 0.5 : 0))) / n)]);
  const deep = R * Math.cos(Math.PI / n);
  const inside = (x: number, y: number) => Math.min(...p.map((a, i) => { const b = p[(i + 1) % n]; const [mx, my] = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2]; const l = Math.hypot(mx, my); return deep - (x * mx + y * my) / l; }));
  sheet.part(() => sheet.field([-R, -R, R, R], (x, y) => { const d = inside(x, y); return d < 6 ? 0 : 0.18 + 0.3 * clamp((y + R) / (2 * R)); }));
  p.forEach((a, i) => sheet.part(() => {
    const b = p[(i + 1) % n];
    sheet.row([a, b], { size: 0.86, every: 7, tone: 'sea', flow: true });
    sheet.dot(a[0], a[1], 1.7);
  }));
  const each = ((n - 2) * 180) / n;
  sheet.part(() => {
    sheet.text(0, -12, `${number(each)}°`, { size: 34, weight: 680 });
    sheet.text(0, 18, 'in each corner', { size: 15, tone: 'soft' });
    sheet.text(0, R + 42, `${n} sides, ${number((n - 2) * 180)}° in all`, { size: 18, weight: 620 });
  });
  return sheet;
}

/** Chances one after the other: they multiply along each way. */
export function chances(root: Branch): Sheet {
  const sheet = new Sheet();
  const [colW, rowH] = [206, 58];
  let next = 0;
  const said = (v: number) => (v > 1 ? `${number(v)}%` : number(Math.round(v * 1e4) / 1e4));
  const spots = new Map<Branch, readonly [number, number, number]>();
  const walk = (b: Branch, deep: number, share: number): number => {
    const own = b.value === undefined ? share : share * (b.value > 1 ? b.value / 100 : b.value);
    const ys = b.children.map((c) => walk(c, deep + 1, own));
    const y = ys.length > 0 ? (ys[0] + ys[ys.length - 1]) / 2 : next++ * rowH;
    spots.set(b, [deep * colW, y, own]);
    return y;
  };
  walk(root, 0, 1);
  const draw = (b: Branch, parent?: Branch) => {
    const [x, y, own] = spots.get(b)!;
    const lines = wrap(b.label, 116, 16, 2);
    const w = Math.max(...lines.map((l) => width(l, 16, 600))) + 30;
    sheet.part(() => {
      if (parent !== undefined) {
        const [px, py] = spots.get(parent)!;
        const line = bezier([px + 66, py], [px + 110, py], [x - w / 2 - 70, y], [x - w / 2 - 14, y], 60);
        sheet.row(line, { size: 0.4, tone: 'sea', arrow: true });
        const mid = line[34];
        if (b.value !== undefined) sheet.text(mid[0], mid[1], said(b.value), { size: 16, weight: 650 });
      }
      sheet.chip(x, y, w, lines.length * 19 + 14, { reach: 20, strong: 0.6, ...(parent === undefined ? { fill: 'ink' as const } : {}) });
      sheet.lines(x, y, lines, { size: 16, weight: 600, clear: false, tone: parent === undefined ? 'paper' : 'ink' });
      if (b.children.length === 0) sheet.text(x + w / 2 + 26, y, said(own > 1 ? own / 100 : own), { size: 18, weight: 670, anchor: 'start', tone: 'ink' });
    });
    for (const c of b.children) draw(c, b);
  };
  draw(root);
  return sheet;
}
