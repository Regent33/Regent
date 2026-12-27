// Classics of computer science: walking a net wide or deep, the shortest code,
// from one word to another, and cells that live and die by three rules.
import type { MoreOf } from '../kinds';
import { editTable, huffman as shorten, type Twin } from '../learning';
import { nameWidth, runner, standing, wayBetween } from './algorithms';
import { bezier, width } from './lines';
import { type At, clamp, Sheet, type Tone } from './press';

/** The order in which everything is visited, and through which neighbour. */
export function visits(links: readonly { from: string; to: string }[], start: string, deep: boolean): { name: string; via?: string }[] {
  const near = (n: string) => links.flatMap((l) => (l.from === n ? [l.to] : l.to === n ? [l.from] : []));
  const [out, seen, open]: [{ name: string; via?: string }[], Set<string>, { name: string; via?: string }[]] = [[], new Set(), [{ name: start }]];
  while (open.length > 0) {
    const at = deep ? open.pop()! : open.shift()!;
    if (seen.has(at.name)) continue;
    seen.add(at.name);
    out.push(at);
    const next = near(at.name).filter((n) => !seen.has(n)).map((name) => ({ name, via: at.name }));
    open.push(...(deep ? next.reverse() : next));
  }
  return out;
}

export function traversal(s: MoreOf<'traversal'>): Sheet {
  const sheet = new Sheet();
  const names = [...new Set([s.start, ...s.links.flatMap((l) => [l.from, l.to])])].slice(0, 14);
  const links = s.links.filter((l) => names.includes(l.from) && names.includes(l.to) && l.from !== l.to);
  const at = standing(names, links, s.start);
  const order = visits(links, s.start, s.kind === 'depth');
  const BEAT = 0.7;
  const all = order.length * BEAT + 1.6;
  links.forEach((l) => sheet.part(() => {
    const used = order.some((o) => (o.name === l.to && o.via === l.from) || (o.name === l.from && o.via === l.to));
    const line = wayBetween(at, l.from, l.to);
    if (line.length > 1) sheet.row(line, { size: used ? 0.6 : 0.24, tone: used ? 'sea' : 'soft' });
  }));
  names.forEach((n) => sheet.part(() => {
    const [x, y] = at.get(n)!;
    const k = order.findIndex((o) => o.name === n);
    const w = nameWidth(n);
    sheet.chip(x, y, w, 40, { r: 20, reach: 16, strong: 0.6, tone: k === 0 ? 'sea' : 'ink', ...(k === 0 ? { fill: 'sea' as Tone } : {}) });
    sheet.text(x, y, n, { size: 16, weight: 630, clear: false, tone: k === 0 ? 'paper' : 'ink' });
    if (k >= 0) sheet.text(x + w / 2 + 8, y - 25, String(k + 1), { size: 14, weight: 680, tone: 'sea' });
    // It lights up at its turn.
    if (k >= 0) sheet.live([x - w / 2 - 10, y - 30, x + w / 2 + 10, y + 30], (t, pen) => { const since = (t % all) - k * BEAT; if (since < 0) return; const s2 = 0.42 + 0.7 * clamp(1 - since * 1.6); for (let a = 0; a < 26; a++) { const q = (a / 26) * 2 * Math.PI; pen(x + (w / 2 + 9) * Math.cos(q), y + 29 * Math.sin(q), s2, 'sea'); } });
  }));
  const low = Math.max(...[...at.values()].map((p) => p[1]));
  const mid = Math.max(...[...at.values()].map((p) => p[0])) / 2;
  sheet.part(() => { sheet.text(mid, low + 64, s.kind === 'depth' ? 'Depth first: as far as it goes, then back' : 'Breadth first: all neighbours, then theirs', { size: 18, weight: 640 }); sheet.text(mid, low + 90, order.map((o) => o.name).join(', '), { size: 15, tone: 'soft' }); });
  return sheet;
}

export function huffman(s: MoreOf<'huffman'>): Sheet {
  const sheet = new Sheet();
  const { root, codes } = shorten(s.text);
  const at = new Map<Twin, At>();
  let next = 0;
  const step = 56;
  const lay = (t: Twin, deep: number): number => { const x = t.kids.length === 0 ? next++ * step : t.kids.map((k) => lay(k, deep + 1)).reduce((a, b) => a + b, 0) / 2; at.set(t, [x, deep * 62]); return x; };
  lay(root, 0);
  const show = (c: string) => (c === ' ' ? 'space' : c);
  const draw = (t: Twin, up?: Twin, bit = 0): void => {
    const [x, y] = at.get(t)!;
    sheet.part(() => {
      if (up !== undefined) { const [ux, uy] = at.get(up)!; sheet.row(bezier([ux, uy + 16], [ux, uy + 30], [x, y - 34], [x, y - 20], 24), { size: 0.42, tone: bit === 1 ? 'sea' : 'ink' }); sheet.text((ux + x * 2) / 3 + (bit === 1 ? 10 : -10), y - 36, String(bit), { size: 13, weight: 680, tone: bit === 1 ? 'sea' : 'ink' }); }
      if (t.letter === undefined) return sheet.text(x, y, String(t.count), { size: 14, tone: 'soft', weight: 600 });
      sheet.chip(x, y + 4, Math.max(34, width(show(t.letter), 17, 680) + 18), 34, { r: 10, reach: 12, strong: 0.7 });
      sheet.text(x, y + 4, show(t.letter), { size: 17, weight: 680, clear: false });
      sheet.text(x, y + 38, `${t.count} ×`, { size: 13, tone: 'soft' });
    });
    t.kids.forEach((k, i) => draw(k, t, i));
  };
  draw(root);
  const left = next * step + 44;
  codes.forEach((c, i) => sheet.part(() => {
    const y = i * 27 - 4;
    sheet.text(left, y, show(c.letter), { size: 16, weight: 660, anchor: 'end' });
    [...c.code].forEach((b, k) => sheet.dot(left + 22 + k * 11, y, b === '1' ? 1.05 : 0.5, b === '1' ? 'sea' : 'ink'));
    sheet.text(left + 36 + Math.max(...codes.map((x) => x.code.length)) * 11, y, c.code, { size: 15, anchor: 'start', tone: 'soft' });
  }));
  const bits = codes.reduce((a, c) => a + c.count * c.code.length, 0);
  const low = Math.max(...[...at.values()].map((p) => p[1]), (codes.length - 1) * 27 - 40);
  sheet.part(() => sheet.text((left + 100) / 2, low + 88, `${bits} bits instead of ${s.text.length * 8}`, { size: 18, weight: 640 }));
  return sheet;
}

export function editdistance(s: MoreOf<'editdistance'>): Sheet {
  const sheet = new Sheet();
  const { table, way } = editTable(s.a, s.b);
  const C = 46;
  [...s.b].forEach((c, x) => sheet.part(() => sheet.text((x + 1) * C, -C, c, { size: 20, weight: 660 })));
  [...s.a].forEach((c, y) => sheet.part(() => sheet.text(-C, (y + 1) * C, c, { size: 20, weight: 660 })));
  const most = Math.max(...table.flat());
  table.forEach((row, y) => sheet.part(() => row.forEach((v, x) => {
    const on = way.some((p) => p.x === x && p.y === y);
    if (on) sheet.field([x * C - 16, y * C - 16, x * C + 16, y * C + 16], () => 0.72, 'sea');
    else sheet.field([x * C - 16, y * C - 16, x * C + 16, y * C + 16], () => 0.08 + 0.2 * (1 - v / most));
    sheet.text(x * C, y * C, String(v), { size: 16, weight: on ? 700 : 480, tone: on ? 'ink' : 'soft' });
  })));
  sheet.part(() => runner(sheet, way.map((p): At => [p.x * C, p.y * C - 18]), 0.34));
  const n = table[s.a.length][s.b.length];
  sheet.part(() => sheet.text((s.b.length * C) / 2 - C / 2, (s.a.length + 1) * C + 18, `${n === 1 ? 'One change' : `${n} changes`} from ${s.a} to ${s.b}`, { size: 18, weight: 640 }));
  return sheet;
}

/** Conway's rules: two or three neighbours keep a cell alive, three wake one up. */
export function cellular(s: MoreOf<'cellular'>): Sheet {
  const sheet = new Sheet();
  const [w, h] = [Math.max(30, ...s.rows.map((r) => r.length + 6)), Math.max(18, s.rows.length + 6)];
  const [dx, dy] = [Math.floor((w - Math.max(...s.rows.map((r) => r.length))) / 2), Math.floor((h - s.rows.length) / 2)];
  let now = new Uint8Array(w * h);
  s.rows.forEach((r, y) => [...r].forEach((c, x) => { if (/[^\s.0_-]/.test(c)) now[(y + dy) * w + x + dx] = 1; }));
  const lives = [now];
  // ponytail: 160 generations kept in memory (under 100 KB), then it begins again.
  for (let g = 1; g < 160; g++) {
    const next = new Uint8Array(w * h);
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
      let n = 0;
      for (let b = -1; b <= 1; b++) for (let a = -1; a <= 1; a++) if (a !== 0 || b !== 0) n += now[((y + b + h) % h) * w + ((x + a + w) % w)];
      next[y * w + x] = n === 3 || (n === 2 && now[y * w + x] === 1) ? 1 : 0;
    }
    lives.push((now = next));
  }
  const C = 17;
  sheet.part(() => sheet.live([-C / 2, -C / 2, (w - 0.5) * C, (h - 0.5) * C], (t, pen) => {
    const k = (t / 0.22) % lives.length;
    const [g, q] = [Math.floor(k), clamp((k % 1) * 2)];
    const [a, b] = [lives[Math.max(0, g - 1)], lives[g]];
    for (let i = 0; i < b.length; i++) { const v = a[i] + (b[i] - a[i]) * q; pen((i % w) * C, Math.floor(i / w) * C, 0.16 + 1.5 * v, v > 0.05 ? (a[i] === 0 ? 'sea' : 'ink') : 'soft'); }
  }));
  sheet.part(() => sheet.text(((w - 1) * C) / 2, h * C + 22, 'Three neighbours wake a cell, two or three keep it alive', { size: 16, tone: 'soft' }));
  return sheet;
}
