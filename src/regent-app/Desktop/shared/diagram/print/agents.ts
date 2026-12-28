// Models that act: a tree of questions, an agent and its tools, looking things
// up before answering, and a robot that learned its way.
import type { MoreOf } from '../kinds';
import type { Fork } from '../kinds/learning';
import { learnWay } from '../learning';
import { runner } from './algorithms';
import { bezier, width, wrap } from './lines';
import { type At, clamp, Sheet, type Tone } from './press';

export function decisiontree(s: MoreOf<'decisiontree'>): Sheet {
  const sheet = new Sheet();
  const at = new Map<Fork, At>();
  let next = 0;
  const lay = (f: Fork, deep: number): number => { const x = f.yes === undefined ? next++ * 148 : (lay(f.yes, deep + 1) + lay(f.no!, deep + 1)) / 2; at.set(f, [x, deep * 112]); return x; };
  lay(s.root, 0);
  // The example falls through the tree, one answer after the other.
  const way: Fork[] = [s.root];
  for (const yes of s.answers) { const to = yes ? way[way.length - 1].yes : way[way.length - 1].no; if (to === undefined) break; way.push(to); }
  const draw = (f: Fork, up?: Fork, side = ''): void => {
    const [x, y] = at.get(f)!;
    const lit = s.answers.length > 0 && way.includes(f);
    const end = f.yes === undefined;
    sheet.part(() => {
      const lines = wrap(f.ask, 118, 15, 3, 600);
      const [w, h] = [Math.max(...lines.map((l) => width(l, 15, 600))) + 30, lines.length * 19 + 20];
      if (up !== undefined) { const [ux, uy] = at.get(up)!; sheet.row(bezier([ux, uy + 38], [ux, uy + 66], [x, y - h / 2 - 34], [x, y - h / 2 - 10], 30), { size: lit ? 0.76 : 0.36, tone: lit ? 'sea' : 'ink' }); sheet.text((ux + x * 2) / 3 + (x < ux ? -14 : 14), y - h / 2 - 32, side, { size: 13, tone: 'soft', weight: 620 }); }
      sheet.chip(x, y, w, h, { r: end ? h / 2 : 12, reach: 22, strong: 0.66, tone: lit ? 'sea' : 'ink', ...(end && lit ? { fill: 'sea' as Tone } : up === undefined ? { fill: 'ink' as Tone } : {}) });
      sheet.lines(x, y, lines, { size: 15, weight: 600, clear: false, tone: (end && lit) || up === undefined ? 'paper' : 'ink' });
    });
    if (f.yes) draw(f.yes, f, 'Yes');
    if (f.no) draw(f.no, f, 'No');
  };
  draw(s.root);
  if (way.length > 1) sheet.part(() => runner(sheet, way.map((f): At => { const [x, y] = at.get(f)!; return [x, y - 40]; }), 0.8));
  return sheet;
}

/** Think, act, look, and again, until the goal is reached. */
export function agent(s: MoreOf<'agent'>): Sheet {
  const sheet = new Sheet();
  const R = 132;
  const spots = [-90, 30, 150].map((d): At => [R * Math.cos((d * Math.PI) / 180), R * Math.sin((d * Math.PI) / 180)]);
  sheet.part(() => { sheet.disc(0, 0, 66, { strong: 0.34, soft: 60, tone: 'sea' }); sheet.lines(0, 0, wrap(s.goal, 128, 16, 4, 650), { size: 16, weight: 650 }); });
  s.steps.forEach((name, i) => sheet.part(() => {
    const [x, y] = spots[i];
    const w = Math.max(76, width(name, 18, 650) + 34);
    sheet.chip(x, y, w, 42, { fill: i === 1 ? 'sea' : 'ink' });
    sheet.text(x, y, name, { size: 18, weight: 650, tone: 'paper', clear: false });
    const [from, to] = [-90 + i * 120 + 30, -90 + (i + 1) * 120 - 30];
    sheet.row(Array.from({ length: 31 }, (_, k): At => { const a = ((from + ((to - from) * k) / 30) * Math.PI) / 180; return [R * Math.cos(a), R * Math.sin(a)]; }), { size: 0.52, tone: 'sea', arrow: true });
  }));
  // At every turn it reaches for another of its tools.
  const [ax, ay] = spots[1];
  const tx = ax + 178;
  const ty = (i: number) => ay - 40 + (i - (s.tools.length - 1) / 2) * 48;
  const lines = s.tools.map((_, i) => bezier([ax + 60, ay], [ax + 100, ay], [tx - 60, ty(i)], [tx - 16, ty(i)], 30));
  s.tools.forEach((tool, i) => sheet.part(() => {
    const w = width(tool, 16, 600) + 30;
    sheet.row(lines[i], { size: 0.24, tone: 'soft' });
    sheet.chip(tx + w / 2, ty(i), w, 34, { r: 11, reach: 14 });
    sheet.text(tx + w / 2, ty(i), tool, { size: 16, weight: 600, clear: false });
  }));
  const TURN = 4.2;
  sheet.part(() => sheet.live([-R - 8, -R - 8, tx, R + 8], (t, pen) => {
    const k = (t % TURN) / TURN;
    const i = Math.floor(t / TURN) % s.tools.length;
    // Around the ring, and in the middle of it out to a tool and back.
    const ring = k < 0.3 ? k / 0.3 / 3 : k < 0.6 ? 1 / 3 : 1 / 3 + ((k - 0.6) / 0.4) * (2 / 3);
    const out = k >= 0.3 && k < 0.6 ? Math.sin(((k - 0.3) / 0.3) * Math.PI) : -1;
    if (out >= 0) { const line = lines[i]; for (const [lag, size] of [[0, 1.6], [2, 1.05]]) { const p = line[clamp(Math.round(out * 30) - lag, 0, 30)]; pen(p[0], p[1], size, 'sea'); } }
    else for (const [lag, size] of [[0, 1.7], [0.012, 1.15], [0.024, 0.75]]) { const a = -Math.PI / 2 + (ring - lag) * 2 * Math.PI; pen(R * Math.cos(a), R * Math.sin(a), size, 'sea'); }
  }));
  return sheet;
}

export function retrieval(s: MoreOf<'retrieval'>): Sheet {
  const sheet = new Sheet();
  const docs = [...s.documents].sort((a, b) => b.score - a.score);
  const take = Math.min(Math.round(s.take), docs.length);
  const W = Math.max(...docs.map((d) => width(d.name, 15, 600))) + 34;
  const y = (i: number) => (i - (docs.length - 1) / 2) * 54;
  const dx = 232 + W / 2;
  const mx = dx + W / 2 + 236;
  sheet.part(() => { const lines = wrap(s.question, 128, 16, 5, 620); sheet.chip(0, 0, 156, lines.length * 21 + 30, { fill: 'ink' }); sheet.lines(0, 0, lines, { size: 16, weight: 620, tone: 'paper', clear: false }); });
  docs.forEach((d, i) => sheet.part(() => {
    const on = i < take;
    sheet.row(bezier([92, 0], [150, 0], [dx - W / 2 - 80, y(i)], [dx - W / 2 - 14, y(i)], 40), { size: on ? 0.56 : 0.24, tone: on ? 'sea' : 'soft', flow: on });
    sheet.chip(dx, y(i), W, 34, { r: 10, reach: 14, strong: on ? 0.74 : 0.34, tone: on ? 'sea' : 'ink' });
    sheet.text(dx, y(i), d.name, { size: 15, weight: on ? 650 : 520, tone: on ? 'ink' : 'soft', clear: false });
    // How well it fits the question, as a row of dots.
    for (let k = 0; k < 8; k++) sheet.dot(dx + W / 2 + 26 + k * 8, y(i), k < Math.round(d.score * 8) ? 0.9 : 0.2, on ? 'sea' : 'soft');
    if (on) sheet.row(bezier([dx + W / 2 + 96, y(i)], [dx + W / 2 + 150, y(i)], [mx - 110, 0], [mx - 60, 0], 40), { size: 0.56, tone: 'sea', arrow: i === 0 });
  }));
  sheet.part(() => { sheet.disc(mx, 0, 50, { strong: 0.85, soft: 12 }); sheet.chip(mx, 0, 74, 30, { reach: 4, strong: 0.2 }); sheet.text(mx, 0, 'Model', { size: 16, weight: 680 }); });
  if (s.answer !== '') sheet.part(() => { const lines = wrap(s.answer, 190, 16, 4, 620); const h = lines.length * 21 + 26; sheet.row([[mx, 58], [mx, 92]], { size: 0.56, tone: 'sea', arrow: true }); sheet.chip(mx, 112 + h / 2, 214, h, { fill: 'sea', r: 14 }); sheet.lines(mx, 112 + h / 2, lines, { size: 16, weight: 620, tone: 'paper', clear: false }); });
  sheet.part(() => sheet.text(dx, y(docs.length - 1) + 46, `The best ${take === 1 ? 'one goes' : `${take} go`} along`, { size: 15, tone: 'soft' }));
  return sheet;
}

/** Every place shows how good it is to stand there; the robot follows it upward. */
export function gridworld(s: MoreOf<'gridworld'>): Sheet {
  const sheet = new Sheet();
  const cols = Math.max(...s.map.map((r) => r.length));
  const map = s.map.map((r) => r.padEnd(cols, '#'));
  const { worth, way } = learnWay(map);
  const C = Math.min(72, 560 / cols);
  const mid = (x: number, y: number): At => [(x + 0.5) * C, (y + 0.5) * C];
  map.forEach((row, y) => sheet.part(() => [...row].forEach((c, x) => {
    const [cx, cy] = mid(x, y);
    const half = C / 2 - 6;
    if (c === '#') return sheet.field([cx - half, cy - half, cx + half, cy + half], () => 0.92);
    if (c === 'X') { for (let k = -12; k <= 12; k += 6) { sheet.dot(cx + k, cy + k, 0.95); if (k !== 0) sheet.dot(cx + k, cy - k, 0.95); } return; }
    if (c !== 'G') sheet.field([cx - half, cy - half, cx + half, cy + half], () => 0.1 + 0.5 * clamp(worth[y][x]), 'sea');
    if (c === 'S') sheet.text(cx, cy, 'Start', { size: 14, weight: 650 });
    if (c === 'G') { sheet.chip(cx, cy, 48, 32, { fill: 'sea', reach: 16 }); sheet.text(cx, cy, 'Goal', { size: 15, weight: 680, tone: 'paper', clear: false }); }
  })));
  if (way.length > 1) sheet.part(() => runner(sheet, way.map((p) => mid(p.x, p.y)), 0.42));
  const goal = way.length > 1 && map[way[way.length - 1].y][way[way.length - 1].x] === 'G';
  sheet.part(() => sheet.text((cols * C) / 2, map.length * C + 28, goal ? `${way.length - 1} steps: always to the place that is worth more` : 'From here it finds no way to the goal', { size: 17, weight: 630 }));
  return sheet;
}
