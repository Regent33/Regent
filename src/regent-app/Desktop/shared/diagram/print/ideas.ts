// Work and plans: who does what, why something happens, cards on a board,
// strengths and risks, a stair, and a list with ticks.
import type { MoreOf } from '../kinds';
import { bezier, width, wrap } from './lines';
import { type At, Sheet, type Tone } from './press';

export function swimlane(s: MoreOf<'swimlane'>): Sheet {
  const sheet = new Sheet();
  const [colW, rowH] = [150, 92];
  const lane = (name: string) => Math.max(0, s.lanes.findIndex((l) => l.toLowerCase() === name.toLowerCase()));
  // The next step moves on, unless another lane takes over at once.
  const cols: number[] = [];
  s.steps.forEach((_, i) => cols.push(i === 0 ? 0 : cols[i - 1] + (lane(s.steps[i - 1].lane) === lane(s.steps[i].lane) ? 1 : 0.62)));
  const W = cols[cols.length - 1] * colW;
  const at = s.steps.map((p, i) => { const lines = wrap(p.label, 112, 15, 3); return { x: cols[i] * colW, y: lane(p.lane) * rowH, lines, w: Math.max(...lines.map((l) => width(l, 15, 580))) + 30, h: lines.length * 18 + 16 }; });
  s.lanes.forEach((l, i) => sheet.part(() => {
    if (i > 0) sheet.row([[-150, (i - 0.5) * rowH], [W + 80, (i - 0.5) * rowH]], { size: 0.24, tone: 'soft', every: 10 });
    sheet.lines(-162, i * rowH, wrap(l, 120, 17, 2, 650), { size: 17, weight: 650, anchor: 'end' });
  }));
  at.forEach((b, i) => sheet.part(() => {
    const last = i === at.length - 1;
    if (i > 0) {
      const a = at[i - 1];
      const same = a.y === b.y;
      const down = b.y > a.y ? 1 : -1;
      const line: At[] = same ? [[a.x + a.w / 2 + 12, a.y], [b.x - b.w / 2 - 14, b.y]] : bezier([a.x, a.y + down * (a.h / 2 + 10)], [a.x, a.y + down * (a.h / 2 + 44)], [b.x, b.y - down * (b.h / 2 + 46)], [b.x, b.y - down * (b.h / 2 + 14)], 40);
      sheet.row(line, { size: 0.42, tone: 'sea', arrow: true });
    }
    sheet.chip(b.x, b.y, b.w, b.h, { reach: 18, strong: 0.7, ...(i === 0 ? { fill: 'ink' as Tone } : last ? { fill: 'sea' as Tone } : {}) });
    sheet.lines(b.x, b.y, b.lines, { size: 15, weight: 580, clear: false, tone: i === 0 || last ? 'paper' : 'ink' }, 1.2);
  }));
  return sheet;
}

/** The bones of a fish: causes lead into the spine, the spine to what they cause. */
export function fishbone(s: MoreOf<'fishbone'>): Sheet {
  const sheet = new Sheet();
  const pairs = Math.ceil(s.causes.length / 2);
  const colW = 178;
  const W = pairs * colW + 40;
  sheet.part(() => {
    sheet.row([[0, 0], [W, 0]], { size: 0.8, tone: 'sea', arrow: true });
    const lines = wrap(s.effect, 150, 19, 3, 660);
    const w = Math.max(...lines.map((l) => width(l, 19, 660))) + 40;
    sheet.chip(W + 22 + w / 2, 0, w, lines.length * 24 + 26, { fill: 'ink' });
    sheet.lines(W + 22 + w / 2, 0, lines, { size: 19, weight: 660, tone: 'paper', clear: false });
  });
  s.causes.forEach((c, i) => sheet.part(() => {
    const side = i % 2 === 0 ? -1 : 1;
    const foot = (Math.floor(i / 2) + 1) * colW - 8;
    const tall = 62 + Math.max(1, c.items.length) * 26;
    const top: At = [foot - tall * 0.5, side * tall];
    sheet.row([top, [foot, side * 10]], { size: 0.56, flow: true });
    sheet.text(top[0], top[1] + side * 18, c.label, { size: 17, weight: 660 });
    c.items.forEach((t, k) => {
      const q = (k + 1) / (c.items.length + 1);
      const [x, y] = [top[0] + (foot - top[0]) * q, top[1] * (1 - q) + side * 10 * q];
      sheet.row([[x - 34, y], [x - 8, y]], { size: 0.32, tone: 'soft', flow: true });
      sheet.text(x - 42, y, t, { size: 14, anchor: 'end' });
    });
  }));
  return sheet;
}

export function board(s: MoreOf<'board'>): Sheet {
  const sheet = new Sheet();
  const [w, gap] = [196, 26];
  s.columns.forEach((c, i) => {
    const x = i * (w + gap);
    const last = i === s.columns.length - 1;
    sheet.part(() => {
      sheet.text(x - w / 2 + 6, 0, c.name, { size: 18, weight: 670, anchor: 'start' });
      sheet.text(x + w / 2 - 6, 0, String(c.cards.length), { size: 16, tone: 'soft', anchor: 'end' });
      sheet.row([[x - w / 2 + 4, 22], [x + w / 2 - 4, 22]], { size: 0.62, tone: last ? 'sea' : 'ink', flow: true });
    });
    let y = 42;
    for (const card of c.cards) sheet.part(() => {
      const lines = wrap(card, w - 40, 15, 3);
      const h = lines.length * 19 + 20;
      sheet.chip(x, y + h / 2, w - 16, h, { r: 12, reach: 12, strong: 0.5, tone: last ? 'sea' : 'ink' });
      sheet.lines(x - w / 2 + 22, y + h / 2, lines, { size: 15, anchor: 'start', clear: false });
      y += h + 20;
    });
  });
  return sheet;
}

export function swot(s: MoreOf<'swot'>): Sheet {
  const sheet = new Sheet();
  const w = 296;
  const all = [['Strengths', s.strengths, 'sea'], ['Weaknesses', s.weaknesses, 'ink'], ['Opportunities', s.opportunities, 'sea'], ['Threats', s.threats, 'ink']] as const;
  const lines = all.map(([, items]) => items.map((t) => wrap(t, w - 44, 15, 3)));
  const tall = lines.map((l) => l.reduce((a, x) => a + x.length * 19 + 10, 56));
  const h = [Math.max(tall[0], tall[1]), Math.max(tall[2], tall[3])];
  all.forEach(([name, , tone], i) => sheet.part(() => {
    const [col, row] = [i % 2, Math.floor(i / 2)];
    const [l, t] = [col * (w + 34), row === 0 ? 0 : h[0] + 34];
    // A soft cloud of dots on the side where no words are.
    const cloud: At = [l + w - 62, t + h[row] * (row === 0 ? 0.62 : 0.42)];
    sheet.field([l, t, l + w, t + h[row]], (x, y) => 0.62 * Math.max(0, 1 - Math.hypot((x - cloud[0]) / 112, (y - cloud[1]) / (h[row] * 0.62))) ** 0.9, tone);
    sheet.text(l + 14, t + 22, name, { size: 20, weight: 680, anchor: 'start' });
    let y = t + 56;
    for (const text of lines[i]) {
      sheet.dot(l + 18, y, 0.95, tone);
      sheet.lines(l + 34, y + (text.length - 1) * 9.5, text, { size: 15, anchor: 'start' });
      y += text.length * 19 + 10;
    }
  }));
  return sheet;
}

export function stairs(s: MoreOf<'stairs'>): Sheet {
  const sheet = new Sheet();
  const [w, up] = [Math.max(118, Math.min(150, 660 / s.steps.length)), 52];
  s.steps.forEach((p, i) => sheet.part(() => {
    const [x, y] = [i * w, -i * up];
    const last = i === s.steps.length - 1;
    sheet.field([x, y, x + w - 6, y + 46 + i * 8], (_, py) => 0.92 * Math.max(0, 1 - (py - y) / (52 + i * 8)) ** 1.2, last ? 'sea' : 'ink');
    const [name, more] = [wrap(p.label, w - 14, 16, 2, 650), p.detail === '' ? [] : wrap(p.detail, w - 14, 13, 3)];
    let ty = y - 16 - more.length * 16 - name.length * 20;
    for (const l of name) { sheet.text(x + 2, ty + 10, l, { size: 16, weight: 650, anchor: 'start' }); ty += 20; }
    for (const l of more) { sheet.text(x + 2, ty + 7, l, { size: 13, tone: 'soft', anchor: 'start' }); ty += 16; }
  }));
  // Someone who climbs them.
  const n = s.steps.length;
  sheet.part(() => sheet.live([0, -n * up - 20, n * w, 0], (t, pen) => {
    const k = (t % (n * 0.9 + 1.4)) / 0.9;
    const i = Math.min(n - 1, Math.floor(k));
    const q = i === n - 1 ? 0.5 : k - i;
    const [x, y] = [(i + 0.5 + (q > 0.5 ? q - 0.5 : 0)) * w + (q > 0.5 ? 0 : (q - 0.5) * w * 0.6), -(i + (q > 0.7 ? (q - 0.7) / 0.3 : 0)) * up - 9 - 9 * Math.abs(Math.sin(k * Math.PI * 2))];
    pen(x, y, 1.6, 'sea');
  }));
  return sheet;
}

export function checklist(s: MoreOf<'checklist'>): Sheet {
  const sheet = new Sheet();
  const done = s.items.filter((i) => i.done).length;
  const next = s.items.findIndex((i) => !i.done);
  let y = 0;
  s.items.forEach((it, i) => {
    const lines = wrap(it.label, 460, 18, 2, 580);
    const at = y;
    sheet.part(() => {
      if (it.done) sheet.row([[-10, at], [-3, at + 8], [12, at - 10]], { size: 0.72, tone: 'sea', every: 5 });
      else for (let k = 0; k < 16; k++) sheet.dot(11 * Math.cos((k * Math.PI) / 8), at + 11 * Math.sin((k * Math.PI) / 8), i === next ? 0.62 : 0.34, i === next ? 'ink' : 'soft');
      sheet.lines(36, at + (lines.length - 1) * 11, lines, { size: 18, weight: i === next ? 660 : 540, anchor: 'start', tone: it.done ? 'soft' : 'ink' });
    });
    y += lines.length * 22 + 18;
  });
  sheet.part(() => {
    const [n, W] = [s.items.length, 420];
    for (let x = 0; x <= W; x += 8) for (const dy of [0, 8]) sheet.dot(x, y + 14 + dy, x / W <= done / n && done > 0 ? 0.92 : 0.24, x / W <= done / n && done > 0 ? 'sea' : 'soft', dy === 0 ? x : -1, W);
    sheet.text(W + 24, y + 18, `${done} of ${n}`, { size: 18, weight: 660, anchor: 'start' });
  });
  return sheet;
}
