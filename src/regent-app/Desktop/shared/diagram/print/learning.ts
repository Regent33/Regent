// Learning from points: walking down a slope, finding groups, asking the
// neighbours, drawing a border, fitting a curve, and how good it became.
import type { MoreOf } from '../kinds';
import { descend, evened, fitted, kmeans, missOnNew, nearest, roc as curve, separate, type Spot } from '../learning';
import { formula } from '../space/formula';
import { frame, type Frame, room } from './axes';
import { number, through } from './lines';
import { about } from './mechanics';
import { type At, clamp, Sheet, type Tone } from './press';

const TONES: readonly Tone[] = ['sea', 'ink', 'soft', 'sea', 'ink'];
const frameOf = (sheet: Sheet, points: readonly Spot[], x: string, y: string, h = 320): Frame => frame(sheet, room(points.map((p) => p.x)), room(points.map((p) => p.y)), { w: 560, h, xName: x, yName: y });
/** One point; the fourth and fifth group are rings, so nobody has to tell colours apart. */
const mark = (sheet: Sheet, x: number, y: number, group: number, size = 1.6) => {
  if (group < 3) return sheet.dot(x, y, size, TONES[group]);
  for (let k = 0; k < 6; k++) sheet.dot(x + 5 * Math.cos((k * Math.PI) / 3), y + 5 * Math.sin((k * Math.PI) / 3), 0.44, TONES[group]);
};
const legend = (sheet: Sheet, names: readonly string[], y: number, w = 560) => sheet.part(() => names.forEach((n, i) => { const x = ((i + 0.5) * w) / names.length; mark(sheet, x - 12, y, i); sheet.text(x, y, n, { size: 15, weight: 620, anchor: 'start' }); }));

export function descent(s: MoreOf<'descent'>): Sheet {
  const sheet = new Sheet();
  const f = (x: number) => formula(s.y)!(x, 0);
  const steps = descend(f, s.start, s.rate, Math.round(s.steps));
  const inside = steps.filter((x) => Math.abs(x) < 1e4);
  const [a, b] = [Math.min(s.x[0], ...inside.slice(0, 4)), Math.max(s.x[1], ...inside.slice(0, 4))];
  const xs = Array.from({ length: 121 }, (_, i) => a + ((b - a) * i) / 120);
  const ys = xs.map(f).filter(Number.isFinite);
  const [lo, hi] = [Math.min(...ys), Math.max(...ys)];
  const at = frame(sheet, [a, b], [Math.min(lo, 0), hi + (hi - lo) * 0.06], { w: 560, h: 320, yName: 'how wrong it is' });
  sheet.part(() => sheet.row(xs.map((x): At => [at.x(x), at.y(f(x))]), { size: 0.6, every: 7 }));
  const shown = steps.filter((x) => x >= a && x <= b);
  sheet.part(() => shown.forEach((x, i) => sheet.dot(at.x(x), at.y(f(x)) - 12, i === 0 ? 1.5 : 0.95, 'sea')));
  sheet.part(() => sheet.live([0, -30, at.w, at.h], (t, pen) => {
    const k = (t % (shown.length * 0.55 + 1.2)) / 0.55;
    const i = Math.min(shown.length - 1, Math.floor(k));
    const q = i === shown.length - 1 ? 0 : (1 - Math.cos(Math.PI * (k - i))) / 2;
    const x = shown[i] + ((shown[i + 1] ?? shown[i]) - shown[i]) * q;
    for (let r = 0; r < 7; r++) pen(at.x(x) + (r === 0 ? 0 : 7 * Math.cos((r * Math.PI) / 3)), at.y(f(x)) - 13 + (r === 0 ? 0 : 7 * Math.sin((r * Math.PI) / 3)), 1, 'sea');
  }));
  const end = steps[steps.length - 1];
  const lost = Math.abs(end) > Math.abs(s.start) * 1.5 + 1 || steps.length <= s.steps;
  sheet.part(() => { sheet.text(at.w / 2, at.h + 62, lost ? `The steps are too large: it runs away from the valley` : `${steps.length - 1} steps from ${number(s.start)} to ${about(end)}`, { size: 18, weight: 640 }); sheet.text(at.w / 2, at.h + 88, `Each step: the slope times ${s.rate}`, { size: 15, tone: 'soft' }); });
  return sheet;
}

export function clusters(s: MoreOf<'clusters'>): Sheet {
  const sheet = new Sheet();
  const at = frameOf(sheet, s.points, s.x, s.y);
  const { rounds, group } = kmeans(s.points, Math.round(s.k));
  const last = rounds[rounds.length - 1];
  last.forEach((m, g) => sheet.part(() => {
    const own = s.points.filter((_, i) => group[i] === g);
    // A soft cloud under each group, as wide as the group is.
    const spread = (k: 'x' | 'y', of: (v: number) => number) => 34 + Math.max(0, ...own.map((p) => Math.abs(of(p[k]) - of(m[k]))));
    const [rx, ry] = [spread('x', at.x), spread('y', at.y)];
    const [cx, cy] = [at.x(m.x), at.y(m.y)];
    sheet.field([cx - rx, cy - ry, cx + rx, cy + ry], (x, y) => 0.34 * clamp(1.15 - Math.hypot((x - cx) / rx, (y - cy) / ry)), TONES[g]);
    for (const p of own) mark(sheet, at.x(p.x), at.y(p.y), g);
    sheet.text(cx, cy - ry - 6, s.names[g] ?? `Group ${g + 1}`, { size: 16, weight: 640 });
  }));
  sheet.part(() => sheet.live([0, 0, at.w, at.h], (t, pen) => {
    const k = clamp((t % (rounds.length * 0.8 + 2.4)) / 0.8, 0, rounds.length - 1);
    const i = Math.min(rounds.length - 1, Math.floor(k));
    const q = (1 - Math.cos(Math.PI * (k - i))) / 2;
    last.forEach((_, g) => {
      const [a, b] = [rounds[i][g], rounds[Math.min(i + 1, rounds.length - 1)][g]];
      const [x, y] = [at.x(a.x + (b.x - a.x) * q), at.y(a.y + (b.y - a.y) * q)];
      for (const [dx, dy] of [[0, 0], [7, 0], [-7, 0], [0, 7], [0, -7], [14, 0], [-14, 0], [0, 14], [0, -14]]) pen(x + dx, y + dy, 0.85);
    });
  }));
  sheet.part(() => sheet.text(at.w / 2, at.h + 66, `The middles stand still after ${rounds.length === 2 ? 'one round' : `${rounds.length - 1} rounds`}`, { size: 17, weight: 620 }));
  return sheet;
}

export function neighbors(s: MoreOf<'neighbors'>): Sheet {
  const sheet = new Sheet();
  const at = frameOf(sheet, [...s.points, s.new], s.x, s.y);
  const { near, says, votes } = nearest(s.points, s.new, s.k);
  const names = [...new Set(s.points.map((p) => p.group))].slice(0, 5);
  const [nx, ny] = [at.x(s.new.x), at.y(s.new.y)];
  sheet.part(() => near.forEach((p) => sheet.row([[nx, ny], [at.x(p.x), at.y(p.y)]], { size: 0.4, tone: p.group === says ? 'sea' : 'soft', flow: true })));
  names.forEach((n, g) => sheet.part(() => s.points.filter((p) => p.group === n).forEach((p) => mark(sheet, at.x(p.x), at.y(p.y), g))));
  sheet.part(() => {
    sheet.chip(nx, ny, 26, 26, { r: 13, reach: 26, tone: 'sea' });
    sheet.text(nx, ny, '?', { size: 19, weight: 700, clear: false });
  });
  legend(sheet, names, at.h + 66);
  sheet.part(() => sheet.text(at.w / 2, at.h + 102, `${votes} of the ${near.length} nearest say ${says}`, { size: 18, weight: 640 }));
  return sheet;
}

export function boundary(s: MoreOf<'boundary'>): Sheet {
  const sheet = new Sheet();
  const at = frameOf(sheet, s.points, s.x, s.y);
  const { chance, first, right } = separate(s.points);
  const [[x0, x1], [y0, y1]] = [room(s.points.map((p) => p.x)), room(s.points.map((p) => p.y))];
  // The surer it is, the larger its dots; along the border there are none.
  sheet.part(() => sheet.field([4, 4, at.w - 4, at.h - 8], (x, y) => { const c = chance({ x: x0 + (x / at.w) * (x1 - x0), y: y1 - (y / at.h) * (y1 - y0) }); return [0.52 * Math.abs(c - 0.5) * 2, c > 0.5 ? 'sea' : 'soft']; }));
  const names = [first, s.points.find((p) => p.group !== first)!.group];
  names.forEach((n, g) => sheet.part(() => s.points.filter((p) => p.group === n).forEach((p) => mark(sheet, at.x(p.x), at.y(p.y), g, 1.9))));
  legend(sheet, names, at.h + 66);
  sheet.part(() => sheet.text(at.w / 2, at.h + 102, `${right} of ${s.points.length} stand on their own side`, { size: 18, weight: 640 }));
  return sheet;
}

export function confusion(s: MoreOf<'confusion'>): Sheet {
  const sheet = new Sheet();
  const [w, h, gap] = [188, 124, 18];
  const top = Math.max(s.tp, s.fp, s.fn, s.tn, 1);
  const cells = [[s.tp, 'Rightly found', true], [s.fn, 'Missed', false], [s.fp, 'False alarm', false], [s.tn, 'Rightly left', true]] as const;
  [s.yes, s.no].forEach((n, i) => sheet.part(() => { sheet.text(i * (w + gap) + w / 2, -18, n, { size: 16, weight: 650 }); sheet.text(-16, i * (h + gap) + h / 2, n, { size: 16, weight: 650, anchor: 'end' }); }));
  sheet.part(() => { sheet.text(w + gap / 2, -44, 'The model says', { size: 14, tone: 'soft' }); sheet.text(-16, h + gap / 2, 'It really is', { size: 14, tone: 'soft', anchor: 'end' }); });
  cells.forEach(([n, name, good], i) => sheet.part(() => {
    const [x, y] = [(i % 2) * (w + gap), Math.floor(i / 2) * (h + gap)];
    sheet.field([x + 4, y + 4, x + w - 4, y + h - 4], () => 0.14 + 0.78 * Math.sqrt(n / top), good ? 'sea' : 'ink');
    sheet.text(x + w / 2, y + h / 2 - 8, number(n), { size: 26, weight: 700 });
    sheet.text(x + w / 2, y + h / 2 + 18, name, { size: 14, weight: 600 });
  }));
  const share = (a: number, b: number) => `${Math.round((a / (b || 1)) * 1000) / 10}%`;
  const y = 2 * h + gap + 44;
  sheet.part(() => ([
    [share(s.tp, s.tp + s.fp), `of what it calls ${s.yes} is right (precision)`], [share(s.tp, s.tp + s.fn), `of all ${s.yes} is found (recall)`], [share(s.tp + s.tn, s.tp + s.tn + s.fp + s.fn), 'is right in all (accuracy)'],
  ] as const).forEach(([v, what], i) => { sheet.text(62, y + i * 27, v, { size: 18, weight: 680, anchor: 'end' }); sheet.text(76, y + i * 27, what, { size: 15, anchor: 'start', tone: 'soft' }); }));
  return sheet;
}

export function roc(s: MoreOf<'roc'>): Sheet {
  const sheet = new Sheet();
  const { line, area } = curve(s.cases);
  const at = frame(sheet, [0, 1], [0, 1], { w: 340, h: 340, xName: 'false alarms', yName: 'found' });
  const path = line.map((p): At => [at.x(p.x), at.y(p.y)]);
  sheet.part(() => {
    sheet.field([4, 4, at.w - 4, at.h - 6], (x, y) => { const i = path.findIndex((p) => p[0] >= x); if (i < 1) return 0; const [a, b] = [path[i - 1], path[i]]; const top = a[1] + ((b[1] - a[1]) * (x - a[0])) / (b[0] - a[0] || 1); return y > top + 5 ? 0.42 : 0; }, 'sea');
    sheet.row(path, { size: 0.86, tone: 'sea', every: 7, flow: true });
  });
  sheet.part(() => { sheet.row([[0, at.h], [at.w, 0]], { size: 0.32, tone: 'soft' }); sheet.text(at.w * 0.68, at.h * 0.44, 'Guessing', { size: 14, tone: 'soft', anchor: 'start' }); });
  sheet.part(() => { sheet.text(at.w / 2, at.h + 70, `Area ${Math.round(area * 1000) / 1000}`, { size: 20, weight: 680 }); sheet.text(at.w / 2, at.h + 96, 'the chance that a yes scores higher than a no', { size: 14, tone: 'soft' }); });
  return sheet;
}

export function training(s: MoreOf<'training'>): Sheet {
  const sheet = new Sheet();
  const at = frame(sheet, [1, Math.max(s.train.length, s.test.length)], room([...s.train, ...s.test], true), { w: 560, h: 300, xName: 'round', yName: s.what });
  const path = (v: readonly number[]) => through(v.map((y, i): At => [at.x(i + 1), at.y(y)]));
  // More is better for a hit rate, less for an error.
  const up = /acc|hit|right|score|recall|precision/i.test(s.what);
  const best = s.test.reduce((b, v, i) => ((up ? v > s.test[b] : v < s.test[b]) ? i : b), 0);
  sheet.part(() => sheet.row(path(s.train), { size: 0.62, every: 7, flow: true }));
  sheet.part(() => sheet.row(path(s.test), { size: 0.9, every: 7, tone: 'sea', flow: true }));
  const heart = best < s.test.length - 1;
  sheet.part(() => { const x = at.x(best + 1); sheet.row([[x, at.y(s.test[best]) + 8], [x, at.h]], { size: 0.34, tone: 'soft' }); sheet.dot(x, at.y(s.test[best]), 2, 'sea'); sheet.text(x, at.y(s.test[best]) - 24, `Best after ${best + 1}`, { size: 15, weight: 640 }); });
  legend(sheet, ['On new data', 'On what it learned from'], at.h + 66);
  if (heart) sheet.part(() => sheet.text(at.w / 2, at.h + 102, `After round ${best + 1} it only learns by heart`, { size: 18, weight: 640 }));
  return sheet;
}

export function fit(s: MoreOf<'fit'>): Sheet {
  const sheet = new Sheet();
  const degrees = [...new Set(s.degrees.map((d) => Math.min(Math.round(d), s.points.length - 1)))].sort((a, b) => a - b);
  const miss = degrees.map((d) => missOnNew(s.points, d));
  const best = miss.indexOf(Math.min(...miss));
  const [w, h, gap] = [214, 190, 44];
  const even = evened(s.points);
  const [ys, xs] = [s.points.map((p) => p.y), s.points.map((p) => p.x)];
  const [y0, yw] = [Math.min(...ys), Math.max(...ys) - Math.min(...ys) || 1];
  const [x0, xw] = [Math.min(...xs), Math.max(...xs) - Math.min(...xs) || 1];
  degrees.forEach((d, i) => sheet.part(() => {
    const left = i * (w + gap);
    const f = fitted(s.points, d);
    const line: At[] = [];
    for (let k = 0; k <= 100; k++) { const y = (f(x0 + (xw * k) / 100) - y0) / yw; line.push([left + (w * k) / 100, h - clamp(y, -0.22, 1.22) * h]); }
    sheet.row([[left - 4, h + 34], [left + w + 4, h + 34]], { size: 0.26, tone: 'soft' });
    sheet.row(line, { size: i === best ? 0.86 : 0.56, tone: i === best ? 'sea' : 'ink', every: 6, flow: true });
    for (const p of s.points) { const e = even(p); sheet.dot(left + e.x * w, h - e.y * h, 1.35); }
    sheet.text(left + w / 2, h + 60, i === best ? 'Just right' : i < best ? 'Too simple' : 'Learned by heart', { size: 17, weight: 650 });
    sheet.text(left + w / 2, h + 84, `On new points off by ${about(Math.sqrt(miss[i]))}`, { size: 13, tone: 'soft' });
  }));
  return sheet;
}
