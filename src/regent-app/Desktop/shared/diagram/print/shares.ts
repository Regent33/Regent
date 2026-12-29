// Shares and ties: tiles as large as their part, rings within rings, bubbles,
// who is tied to whom, a day as a ring, and a month.
import type { MoreOf } from '../kinds';
import type { Branch } from '../read';
import { frame, room } from './axes';
import { bezier, number, width, wrap } from './lines';
import { shade } from './many';
import { type At, clamp, Sheet } from './press';

const TAU = 2 * Math.PI;

export function treemap(s: MoreOf<'treemap'>): Sheet {
  const sheet = new Sheet();
  const items = s.items.filter((i) => i.value > 0).sort((a, b) => b.value - a.value);
  const all = items.reduce((a, i) => a + i.value, 0) || 1;
  const cells: { x: number; y: number; w: number; h: number }[] = [];
  /** Halves the rest again and again, always along its longer side. */
  const cut = (list: typeof items, x: number, y: number, w: number, h: number): void => {
    if (list.length <= 1) return void (list.length === 1 && cells.push({ x, y, w, h }));
    const sum = list.reduce((a, i) => a + i.value, 0);
    let [k, part] = [0, 0];
    do part += list[k++].value; while (k < list.length - 1 && part < sum / 2);
    const share = part / sum;
    if (w >= h) { cut(list.slice(0, k), x, y, w * share, h); cut(list.slice(k), x + w * share, y, w * (1 - share), h); }
    else { cut(list.slice(0, k), x, y, w, h * share); cut(list.slice(k), x, y + h * share, w, h * (1 - share)); }
  };
  cut(items, 0, 0, 640, 400);
  items.forEach((it, i) => sheet.part(() => {
    const c = cells[i];
    const look = i === 0 ? { tone: 'sea' as const, size: 0.62 } : { tone: 'ink' as const, size: Math.max(0.14, 0.5 - i * 0.05) };
    sheet.field([c.x + 6, c.y + 6, c.x + c.w - 6, c.y + c.h - 6], (x, y) => { const edge = Math.min(x - c.x, c.x + c.w - x, y - c.y, c.y + c.h - y); return edge < 13 ? look.size * 1.5 : look.size; }, look.tone);
    const lines = wrap(it.name, c.w - 26, 16, 2, 650);
    const fits = c.h > lines.length * 20 + 34 && c.w > 58;
    if (!fits) return void (c.w > 44 && c.h > 26 && sheet.text(c.x + c.w / 2, c.y + c.h / 2, wrap(it.name, c.w - 14, 13, 1)[0] ?? '', { size: 13, weight: 620 }));
    sheet.lines(c.x + c.w / 2, c.y + c.h / 2 - 10, lines, { size: 16, weight: 650 });
    sheet.text(c.x + c.w / 2, c.y + c.h / 2 + lines.length * 10 + 6, `${number(Math.round((it.value / all) * 1000) / 10)}%`, { size: 14, weight: 600 });
  }));
  return sheet;
}

export function sunburst({ root }: MoreOf<'sunburst'>): Sheet {
  const sheet = new Sheet();
  const worth = (b: Branch): number => (b.children.length > 0 ? b.children.reduce((a, c) => a + worth(c), 0) : (b.value ?? 1));
  const ring = 74;
  sheet.part(() => sheet.lines(0, 0, wrap(root.label, 104, 18, 3, 660), { size: 18, weight: 660 }));
  const walk = (b: Branch, deep: number, from: number, to: number, look: number) => {
    if (deep > 0) sheet.part(() => {
      const [r0, r1] = [ring * deep - 6, ring * (deep + 1) - 14];
      const { tone, size } = shade(look);
      sheet.field([-r1, -r1, r1, r1], (x, y) => {
        const r = Math.hypot(x, y);
        const a = (Math.atan2(x, -y) + TAU) % TAU;
        const gap = 5 / Math.max(r, 1);
        return r < r0 || r > r1 || a < from + gap || a > to - gap ? 0 : size * (deep === 1 ? 1 : 0.66);
      }, tone);
      const [mid, r] = [(from + to) / 2, (r0 + r1) / 2];
      const long = (to - from) * r;
      const out = deep === 2 || long < width(b.label, 14, 620) * 0.8;
      if (!out) sheet.lines(Math.sin(mid) * r, -Math.cos(mid) * r, wrap(b.label, 86, 14, 2, 620), { size: 14, weight: 620 });
      else if (to - from > 0.12 && (deep === 2 || b.children.length === 0)) { const q = r1 + 16; const right = Math.sin(mid) >= 0; sheet.text(Math.sin(mid) * q, -Math.cos(mid) * q, b.label, { size: 14, anchor: Math.abs(Math.sin(mid)) < 0.2 ? 'middle' : right ? 'start' : 'end' }); }
    });
    let at = from;
    const all = worth(b) || 1;
    b.children.forEach((c, i) => { const next = at + ((to - from) * worth(c)) / all; walk(c, deep + 1, at, next, deep === 0 ? i : look); at = next; });
  };
  walk(root, 0, 0, TAU, 0);
  return sheet;
}

export function bubble(s: MoreOf<'bubble'>): Sheet {
  const sheet = new Sheet();
  const at = frame(sheet, room(s.bubbles.map((b) => b.x)), room(s.bubbles.map((b) => b.y)), { xName: s.x, yName: s.y });
  const top = Math.max(...s.bubbles.map((b) => b.size), 1e-9);
  const most = s.bubbles.reduce((a, b) => (b.size > a.size ? b : a));
  [...s.bubbles].sort((a, b) => b.size - a.size).forEach((b) => sheet.part(() => {
    const r = 9 + 46 * Math.sqrt(b.size / top);
    const [x, y] = [at.x(b.x), at.y(b.y)];
    sheet.field([x - r, y - r, x + r, y + r], (px, py) => { const d = r - Math.hypot(px - x, py - y); return d < 0 ? 0 : d < 8 ? 0.86 : 0.4; }, b === most ? 'sea' : 'ink');
    sheet.text(x, r > 34 ? y : y - r - 13, b.name, { size: 15, weight: 630 });
  }));
  return sheet;
}

/** Who is tied to whom: names on a circle, the ties through its middle. */
export function relations(s: MoreOf<'relations'>): Sheet {
  const sheet = new Sheet();
  const [n, R] = [s.names.length, 168];
  const spot = (i: number, r = R): At => [r * Math.sin((TAU * i) / n), -r * Math.cos((TAU * i) / n)];
  const top = Math.max(...s.links.map((l) => l.value), 1e-9);
  const ties = s.names.map((name) => s.links.filter((l) => l.a === name || l.b === name).reduce((a, l) => a + l.value, 0));
  const hub = ties.indexOf(Math.max(...ties));
  s.links.forEach((l) => sheet.part(() => {
    const [a, b] = [s.names.indexOf(l.a), s.names.indexOf(l.b)];
    if (a < 0 || b < 0 || a === b) return;
    sheet.row(bezier(spot(a, R - 14), spot(a, R * 0.3), spot(b, R * 0.3), spot(b, R - 14), 50), { size: 0.26 + 0.6 * (l.value / top), tone: a === hub || b === hub ? 'sea' : 'ink', flow: true });
  }));
  s.names.forEach((name, i) => sheet.part(() => {
    const [x, y] = spot(i);
    sheet.disc(x, y, 9 + 12 * Math.sqrt(ties[i] / Math.max(...ties, 1e-9)), { soft: 5, tone: i === hub ? 'sea' : 'ink' });
    const [tx, ty] = spot(i, R + 34);
    const side = Math.sin((TAU * i) / n);
    sheet.text(tx, ty, name, { size: 16, weight: 630, anchor: side > 0.2 ? 'start' : side < -0.2 ? 'end' : 'middle' });
  }));
  return sheet;
}

/** A day as a ring of 24 hours, midnight at the top. */
export function dayring(s: MoreOf<'dayring'>): Sheet {
  const sheet = new Sheet();
  const [r0, r1] = [104, 152];
  const turn = (h: number) => (h / 24) * TAU;
  sheet.part(() => {
    for (let h = 0; h < 24; h++) sheet.dot(Math.sin(turn(h)) * 88, -Math.cos(turn(h)) * 88, h % 6 === 0 ? 1 : 0.42, 'soft');
    for (const h of [0, 6, 12, 18]) sheet.text(Math.sin(turn(h)) * 66, -Math.cos(turn(h)) * 66, String(h), { size: 15, tone: 'soft' });
  });
  s.parts.forEach((p, i) => sheet.part(() => {
    const [a, b] = [turn(p.from), turn(p.to <= p.from ? p.to + 24 : p.to)];
    const { tone, size } = shade(i);
    sheet.field([-r1, -r1, r1, r1], (x, y) => {
      const r = Math.hypot(x, y);
      if (r < r0 || r > r1) return 0;
      const t = (Math.atan2(x, -y) + TAU) % TAU;
      const inside = (q: number) => q > a + 0.02 && q < b - 0.02;
      return inside(t) || inside(t + TAU) ? size : 0;
    }, tone);
    const mid = (a + b) / 2;
    const side = Math.sin(mid);
    const anchor = side > 0.25 ? 'start' : side < -0.25 ? 'end' : 'middle';
    const [x, y] = [side * (r1 + 24), -Math.cos(mid) * (r1 + 24)];
    const clock = (h: number) => `${Math.floor(h) % 24}:${String(Math.round((h % 1) * 60)).padStart(2, '0')}`;
    sheet.text(x, y - 9, p.name, { size: 16, weight: 640, anchor });
    sheet.text(x, y + 10, `${clock(p.from)} to ${clock(p.to)}`, { size: 13, tone: 'soft', anchor });
  }));
  // A hand that goes once around.
  sheet.part(() => sheet.live([-90, -90, 90, 90], (t, pen) => { const a = (t / 24) * TAU; for (let r = 6; r <= 48; r += 7) pen(Math.sin(a) * r, -Math.cos(a) * r, 0.7, 'sea'); }));
  return sheet;
}

export function calendar(s: MoreOf<'calendar'>): Sheet {
  const sheet = new Sheet();
  const now = new Date();
  const [, y, m] = /(\d{4})-(\d{1,2})/.exec(s.month) ?? [];
  const [year, month] = y === undefined ? [now.getFullYear(), Math.max(0, ['jan', 'feb', 'mar', 'apr', 'may', 'jun', 'jul', 'aug', 'sep', 'oct', 'nov', 'dec'].indexOf(s.month.slice(0, 3).toLowerCase()))] : [Number(y), clamp(Number(m), 1, 12) - 1];
  const first = (new Date(year, month, 1).getDay() + 6) % 7;
  const days = new Date(year, month + 1, 0).getDate();
  const [w, h] = [86, 58];
  sheet.part(() => ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'].forEach((d, i) => sheet.text(i * w, -40, d, { size: 14, tone: 'soft' })));
  for (let week = 0; week * 7 < first + days; week++) sheet.part(() => {
    for (let i = 0; i < 7; i++) {
      const d = week * 7 + i - first + 1;
      if (d < 1 || d > days) continue;
      const mark = s.marks.find((k) => Math.round(k.day) === d);
      const [x, cy] = [i * w, week * h];
      if (mark !== undefined) sheet.chip(x, cy, 34, 30, { fill: 'sea', r: 15, reach: 18, strong: 0.7 });
      sheet.text(x, cy, String(d), { size: 16, weight: mark ? 680 : 500, tone: mark ? 'paper' : i > 4 ? 'soft' : 'ink', clear: mark === undefined });
      if (mark !== undefined && mark.label !== '') sheet.text(x, cy + 27, wrap(mark.label, w - 6, 12, 1)[0] ?? '', { size: 12, weight: 600 });
    }
  });
  return sheet;
}
