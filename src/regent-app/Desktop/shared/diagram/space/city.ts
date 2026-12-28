// A repo as a city: every folder a block, every file a building as tall as it
// has lines. And words as places in space, close together when they mean alike.
import type { MoreOf } from '../kinds';
import { type Dot, line, type Part, type Scene, scene, type V, type Word } from './scene';
import { skin } from './skin';
import { solid } from './solid';

export function codecity(s: MoreOf<'codecity'>): Scene {
  const top = Math.max(...s.folders.flatMap((f) => f.files.map((x) => x.lines)), 1);
  // Blocks as squares, set in rows; the largest folders first.
  const blocks = [...s.folders].sort((a, b) => b.files.length - a.files.length).map((f) => ({ ...f, side: Math.ceil(Math.sqrt(f.files.length)) }));
  const wide = Math.max(blocks[0].side, Math.ceil(Math.sqrt(blocks.reduce((a, b) => a + (b.side + 0.8) ** 2, 0))));
  let [x, z, deep, right] = [0, 0, 0, 0];
  const placed = blocks.map((b) => {
    if (x > 0 && x + b.side > wide + 0.5) [x, z, deep] = [0, z + deep + 0.8, 0];
    const at = { ...b, x, z };
    x += b.side + 0.8;
    deep = Math.max(deep, b.side);
    right = Math.max(right, x - 0.8);
    return at;
  });
  const far = Math.max(right, z + deep);
  const k = 1.7 / far;
  const spot = (a: number, b: number) => [(a - right / 2) * k, (b - (z + deep) / 2) * k] as const;
  const parts: Part[] = [];
  const dots: Dot[] = [];
  const words: Word[] = [];
  let tallest: { at: V; name: string; lines: number } | undefined;
  for (const b of placed) {
    const [l, n] = spot(b.x - 0.22, b.z - 0.22);
    const w = (b.side + 0.44) * k;
    for (const [p, q] of [[[l, n], [l + w, n]], [[l + w, n], [l + w, n + w]], [[l + w, n + w], [l, n + w]], [[l, n + w], [l, n]]] as const) dots.push(...line([p[0], -0.5, p[1]], [q[0], -0.5, q[1]], 0.05, 0.5, 'soft'));
    words.push({ at: [l + w / 2, -0.62, n + w + 0.04], text: b.name, size: 15, weight: 660 });
    [...b.files].sort((p, q) => q.lines - p.lines).forEach((f, i) => {
      const h = 0.04 + 0.72 * (f.lines / top) ** 0.7;
      const [cx, cz] = spot(b.x + (i % b.side) + 0.5, b.z + Math.floor(i / b.side) + 0.5);
      parts.push({ shape: 'box', at: [cx, -0.5 + h / 2, cz], size: [0.66 * k, h, 0.66 * k], tone: f.hot || f.lines === top ? 'sea' : 'ink' });
      if (f.lines === top) tallest ??= { at: [cx, -0.5 + h + 0.09, cz], name: f.name, lines: f.lines };
    });
  }
  // Fewer dots on each when there are many, so a large city still turns smoothly.
  const gap = parts.length > 60 ? 0.062 : parts.length > 24 ? 0.048 : 0.038;
  parts.forEach((p, i) => dots.push(...skin(p, gap, i)));
  if (tallest) words.push({ at: tallest.at, text: `${tallest.name}, ${tallest.lines.toLocaleString('en-US')} lines`, weight: 680, size: 16 });
  return scene({ dots, words, solids: parts.map((p, i) => ({ part: i, hit: solid(p) })), pitch: 0.78, yaw: 0.6, zoom: 0.86 });
}

export function meaning(s: MoreOf<'meaning'>): Scene {
  const axis = (i: 0 | 1 | 2) => { const all = s.words.map((w) => w.at[i]); const [a, b] = [Math.min(...all), Math.max(...all)]; return (v: number) => (b === a ? 0 : -0.82 + (1.64 * (v - a)) / (b - a)); };
  const [fx, fy, fz] = [axis(0), axis(1), axis(2)];
  const at = s.words.map((w): V => [fx(w.at[0]), fy(w.at[1]), fz(w.at[2])]);
  const far = (a: V, b: V) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
  const hub = s.words.findIndex((w) => w.word.toLowerCase() === s.near.toLowerCase());
  const close = hub < 0 ? [] : at.map((p, i) => ({ i, d: far(p, at[hub]) })).filter((x) => x.i !== hub).sort((a, b) => a.d - b.d).slice(0, 3).map((x) => x.i);
  const parts = at.map((p, i): Part => { const r = i === hub ? 0.17 : 0.11; return { shape: 'ball', at: p, size: [r, r, r], tone: i === hub || close.includes(i) ? 'sea' : 'ink' }; });
  const dots: Dot[] = parts.flatMap((p, i) => skin(p, 0.028, i));
  for (const i of close) dots.push(...line(at[hub], at[i], 0.045, 0.9, 'sea'));
  // The floor under them, so one sees how deep it is.
  for (let a = -8; a <= 8; a++) for (let b = -8; b <= 8; b++) if ((a + b) % 2 === 0) dots.push({ at: [a / 9, -1, b / 9], s: 0.34, tone: 'soft' });
  at.forEach((p, i) => { if (i === hub || close.includes(i)) dots.push(...line([p[0], -1, p[2]], [p[0], p[1] - 0.08, p[2]], 0.06, 0.4, 'soft')); });
  return scene({ dots, words: s.words.map((w, i) => ({ at: [at[i][0], at[i][1] + 0.13, at[i][2]], text: w.word, size: i === hub ? 18 : 15, weight: i === hub ? 700 : close.includes(i) ? 640 : 540 })), solids: parts.map((p, i) => ({ part: i, hit: solid(p) })), pitch: 0.24, yaw: 0.5 });
}
