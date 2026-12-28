// Inside a computer: its processor shared out, a small memory, words in a tree,
// a heap, a packet on its way, a lock with two keys, and a chain of blocks.
import type { MoreOf } from '../kinds';
import { chained, heaped, type Letter, lock, remember, share, wordTree } from '../systems';
import { bezier, number, plate, width, wrap } from './lines';
import { about } from './mechanics';
import { type At, clamp, Sheet, type Tone } from './press';

const box = (sheet: Sheet, x: number, y: number, w: number, h: number, words: readonly string[], fill?: Tone, tone: Tone = 'ink') => {
  sheet.chip(x, y, w, h, { r: 11, reach: 16, strong: 0.66, tone, ...(fill === undefined ? {} : { fill }) });
  sheet.lines(x, y, words, { size: 16, weight: 620, clear: false, tone: fill === undefined ? 'ink' : 'paper' }, 1.15);
};

export function scheduling(s: MoreOf<'scheduling'>): Sheet {
  const sheet = new Sheet();
  const jobs = s.tasks.map((t) => ({ name: t.name, time: t.time, from: t.from }));
  const { runs, waited } = share(jobs, s.rule, s.slice);
  const [start, end] = [runs[0].from, runs[runs.length - 1].to];
  const [W, rowH] = [620, 46];
  const x = (t: number) => ((t - start) / (end - start || 1)) * W;
  jobs.forEach((j, i) => sheet.part(() => {
    const y = i * rowH;
    sheet.text(-18, y, j.name, { size: 16, weight: 640, anchor: 'end' });
    sheet.row([[x(j.from), y], [W, y]], { size: 0.16, tone: 'soft' });
    for (const r of runs) if (r.job === i) sheet.field([x(r.from) + 3, y - 12, x(r.to) - 3, y + 12], () => 0.88, i % 2 === 0 ? 'sea' : 'ink');
    sheet.text(W + 18, y, `waits ${about(waited[i])}`, { size: 14, tone: 'soft', anchor: 'start' });
  }));
  const low = jobs.length * rowH - 8;
  sheet.part(() => { for (const t of new Set(runs.flatMap((r) => [r.from, r.to]))) if (runs.length < 16 || t === start || t === end) sheet.text(x(t), low, about(t), { size: 13, tone: 'soft' }); });
  sheet.part(() => sheet.live([-6, -20, W + 6, low - 12], (t, pen) => {
    const now = start + ((t * 0.12) % 1.12) * (end - start);
    if (now > end) return;
    const r = runs.find((q) => now >= q.from && now < q.to);
    for (let y = -16; y <= low - 18; y += 8) pen(x(now), y, r !== undefined && Math.abs(y - r.job * rowH) < 16 ? 1.25 : 0.34, r === undefined ? 'soft' : 'ink');
  }));
  const rule = { turns: `Everyone in turns of ${about(s.slice)}`, first: 'First come, first served', shortest: 'The shortest first' }[s.rule];
  sheet.part(() => sheet.text(W / 2, low + 38, `${rule}: each waits ${about(waited.reduce((a, b) => a + b, 0) / waited.length)} on average`, { size: 17, weight: 630 }));
  return sheet;
}

export function cache(s: MoreOf<'cache'>): Sheet {
  const sheet = new Sheet();
  const places = Math.round(s.places);
  const steps = remember(s.asks, places, s.rule);
  const w = Math.max(48, ...s.asks.map((a) => width(a, 16, 620) + 26));
  const [gx, gy] = [w + 12, 44];
  steps.forEach((st, i) => sheet.part(() => {
    const x = i * gx;
    sheet.text(x, -52, s.asks[i], { size: 17, weight: 680, tone: st.hit ? 'sea' : 'ink' });
    sheet.text(x, -30, st.hit ? 'there' : 'fetch', { size: 13, tone: 'soft' });
    // The newest on top, what goes next at the bottom.
    for (let k = 0; k < places; k++) {
      const item = st.held[st.held.length - 1 - k];
      const y = 10 + k * gy;
      if (item === undefined) { sheet.dot(x, y, 0.4, 'soft'); continue; }
      const now = item === s.asks[i];
      if (now && st.hit) sheet.mark(plate(x - w / 2 + 2, y - 16, w - 4, 32, 10), 'sea');
      sheet.chip(x, y, w - 4, 32, { r: 10, reach: 8, strong: now ? 0.8 : 0.32, tone: now ? 'sea' : 'ink' });
      sheet.text(x, y, item, { size: 16, weight: now ? 660 : 520, clear: false, tone: now && st.hit ? 'paper' : 'ink' });
    }
  }));
  const hits = steps.filter((q) => q.hit).length;
  const mid = ((steps.length - 1) * gx) / 2;
  sheet.part(() => { sheet.text(mid, 10 + places * gy + 8, `${hits} of ${steps.length} were there already`, { size: 18, weight: 640 }); sheet.text(mid, 10 + places * gy + 34, s.rule === 'used' ? 'What was not used for longest goes first' : 'What came first goes first', { size: 14, tone: 'soft' }); });
  return sheet;
}

export function trie(s: MoreOf<'trie'>): Sheet {
  const sheet = new Sheet();
  const at = new Map<Letter, At>();
  let next = 0;
  const lay = (l: Letter, deep: number): number => { const x = l.next.length === 0 ? next++ * 54 : l.next.map((n) => lay(n, deep + 1)).reduce((a, v, _, all) => a + v / all.length, 0); at.set(l, [x, deep * 62]); return x; };
  const root = wordTree(s.words.map((w) => w.toLowerCase().replace(/\s/g, '')).filter(Boolean));
  lay(root, 0);
  const draw = (l: Letter, up?: Letter): void => {
    const [x, y] = at.get(l)!;
    sheet.part(() => {
      if (up !== undefined) { const [ux, uy] = at.get(up)!; sheet.row(bezier([ux, uy + 20], [ux, uy + 34], [x, y - 34], [x, y - 20], 24), { size: 0.4, tone: 'ink', flow: true }); }
      if (up === undefined) return sheet.disc(x, y, 13, { soft: 4 });
      sheet.chip(x, y, 32, 32, { r: 16, reach: 13, strong: 0.62, tone: l.ends ? 'sea' : 'ink', ...(l.ends ? { fill: 'sea' as Tone } : {}) });
      sheet.text(x, y, l.letter, { size: 17, weight: 680, clear: false, tone: l.ends ? 'paper' : 'ink' });
    });
    for (const n of l.next) draw(n, l);
  };
  draw(root);
  const low = Math.max(...[...at.values()].map((p) => p[1]));
  const letters = s.words.join('').replace(/\s/g, '').length;
  sheet.part(() => { sheet.text(((next - 1) * 54) / 2, low + 54, `${at.size - 1} letters kept instead of ${letters}`, { size: 18, weight: 640 }); sheet.text(((next - 1) * 54) / 2, low + 80, 'A word ends where it is teal', { size: 14, tone: 'soft' }); });
  return sheet;
}

export function heap(s: MoreOf<'heap'>): Sheet {
  const sheet = new Sheet();
  const all = heaped(s.values, s.kind);
  const deep = Math.floor(Math.log2(all.length));
  const W = Math.max(320, 2 ** deep * 62);
  const at = (i: number): At => { const d = Math.floor(Math.log2(i + 1)); const k = i + 1 - 2 ** d; return [((k + 0.5) * W) / 2 ** d, d * 72]; };
  const cell = Math.max(44, Math.max(...all.map((v) => width(number(v), 16, 640))) + 18);
  const [low, left] = [deep * 72 + 84, (W - all.length * cell) / 2];
  all.forEach((v, i) => sheet.part(() => {
    const [x, y] = at(i);
    if (i > 0) { const [ux, uy] = at((i - 1) >> 1); const far = Math.hypot(x - ux, y - uy); sheet.row([[ux + ((x - ux) * 25) / far, uy + ((y - uy) * 25) / far], [x - ((x - ux) * 25) / far, y - ((y - uy) * 25) / far]], { size: 0.44, flow: true }); }
    sheet.chip(x, y, 40, 40, { r: 20, reach: 15, strong: 0.62, tone: i === 0 ? 'sea' : 'ink', ...(i === 0 ? { fill: 'sea' as Tone } : {}) });
    sheet.text(x, y, number(v), { size: 17, weight: 640, clear: false, tone: i === 0 ? 'paper' : 'ink' });
    // The same as the plain list it is kept in.
    sheet.chip(left + (i + 0.5) * cell, low, cell - 8, 34, { r: 9, reach: 8, strong: 0.4, tone: i === 0 ? 'sea' : 'ink' });
    sheet.text(left + (i + 0.5) * cell, low, number(v), { size: 16, weight: 620, clear: false });
    sheet.text(left + (i + 0.5) * cell, low + 32, String(i), { size: 12, tone: 'soft' });
  }));
  sheet.part(() => sheet.text(W / 2, low + 66, `The ${s.kind === 'min' ? 'smallest' : 'largest'} is always at the top`, { size: 17, weight: 630 }));
  return sheet;
}

/** A message gets one envelope after the other, and loses them again on the other side. */
export function packet(s: MoreOf<'packet'>): Sheet {
  const sheet = new Sheet();
  const w = Math.max(96, Math.min(190, width(s.data, 16, 620) + 34));
  const wide = s.layers.map((l) => Math.max(46, width(l.adds, 14, 620) + 22));
  const rowH = 66;
  const name = Math.max(...s.layers.map((l) => width(l.name, 16, 640)), width('Message', 16, 640)) + 34;
  sheet.part(() => { sheet.text(-14, 0, 'Message', { size: 16, weight: 640, anchor: 'end' }); box(sheet, w / 2, 0, w, 38, wrap(s.data, w - 16, 16, 1, 620), 'ink'); });
  s.layers.forEach((l, i) => sheet.part(() => {
    const y = (i + 1) * rowH;
    let x = -wide.slice(0, i + 1).reduce((a, b) => a + b, 0);
    sheet.text(x - 14, y, l.name, { size: 16, weight: 640, anchor: 'end' });
    for (let k = i; k >= 0; k--) {
      const fresh = k === i;
      if (fresh) sheet.mark(plate(x + 3, y - 18, wide[k] - 6, 36, 10), 'sea');
      sheet.chip(x + wide[k] / 2, y, wide[k] - 6, 36, { r: 10, reach: 9, strong: fresh ? 0.7 : 0.4, tone: fresh ? 'sea' : 'ink' });
      sheet.text(x + wide[k] / 2, y, s.layers[k].adds, { size: 14, weight: 620, clear: false, tone: fresh ? 'paper' : 'ink' });
      x += wide[k];
    }
    sheet.chip(w / 2, y, w, 36, { r: 10, reach: 9, strong: 0.5 });
    sheet.lines(w / 2, y, wrap(s.data, w - 16, 16, 1, 620), { size: 16, weight: 620, clear: false });
    sheet.row([[w / 2, y - rowH + 24], [w / 2, y - 24]], { size: 0.4, tone: 'sea', arrow: true });
  }));
  const [low, left] = [(s.layers.length + 1) * rowH, -wide.reduce((a, b) => a + b, 0) - name + 20];
  sheet.part(() => {
    sheet.row([[left, low], [w, low]], { size: 0.6, tone: 'ink' });
    sheet.live([left, low - 10, w, low + 10], (t, pen) => { const x = left + ((t * 0.32) % 1) * (w - left - 40); for (let k = 0; k < 5; k++) for (const d of [-6, 0, 6]) pen(x + k * 8, low + d, 0.9, k < 3 ? 'sea' : 'ink'); });
    sheet.text((left + w) / 2, low + 34, 'On the way; the other side takes them off again, the last one first', { size: 15, tone: 'soft' });
  });
  return sheet;
}

const raised = (n: number) => String(n).replace(/\d/g, (d) => '⁰¹²³⁴⁵⁶⁷⁸⁹'[Number(d)]);
export function keys(s: MoreOf<'keys'>): Sheet {
  const sheet = new Sheet();
  const k = lock(Math.round(s.p), Math.round(s.q), Math.round(s.message))!;
  const stop = (x: number, title: string, value: string, more: string, fill?: Tone) => sheet.part(() => {
    sheet.text(x, -58, title, { size: 16, weight: 650 });
    box(sheet, x, 0, Math.max(110, width(value, 22, 700) + 44), 58, [value], fill);
    sheet.lines(x, 60, wrap(more, 170, 14, 3), { size: 14, tone: 'soft' });
  });
  stop(0, 'Message', String(Math.round(s.message)), 'only the sender knows it', 'ink');
  stop(300, 'On the way', String(k.locked), 'anyone may see it, nobody can read it');
  stop(600, 'Opened', String(k.back), 'the same number again', 'sea');
  ([[150, 'Open key', `${k.open}, ${k.n}`, 'sea'], [450, 'Own key', `${k.own}, ${k.n}`, 'ink']] as const).forEach(([x, title, value, tone]) => sheet.part(() => {
    sheet.row([[x - 74, 0], [x + 74, 0]], { size: 0.56, tone, arrow: true });
    // A key: a ring, a stem and two teeth.
    for (let a = 0; a < 10; a++) sheet.dot(x - 24 + 11 * Math.cos((a * Math.PI) / 5), -34 + 11 * Math.sin((a * Math.PI) / 5), 0.72, tone);
    sheet.row([[x - 13, -34], [x + 30, -34]], { size: 0.72, tone, every: 6 });
    for (const t of [18, 29]) sheet.row([[x + t, -30], [x + t, -22]], { size: 0.66, tone, every: 5 });
    sheet.text(x, 118, title, { size: 15, weight: 650 });
    sheet.text(x, 140, value, { size: 15, tone: 'soft' });
  }));
  sheet.part(() => sheet.lines(300, 190, [`Lock: ${Math.round(s.message)}${raised(k.open)} divided by ${k.n} leaves ${k.locked}`, `Open: ${k.locked}${raised(k.own)} divided by ${k.n} leaves ${k.back}`], { size: 16, weight: 600 }, 1.5));
  return sheet;
}

export function chain(s: MoreOf<'chain'>): Sheet {
  const sheet = new Sheet();
  const at = s.changed === undefined ? undefined : Math.min(s.blocks.length - 1, Math.round(s.changed));
  const all = chained(s.blocks, at === undefined ? undefined : { at, to: s.to || `${s.blocks[at]}?` });
  const [w, h, gap] = [168, 132, 62];
  all.forEach((b, i) => sheet.part(() => {
    const x = i * (w + gap);
    const touched = i === at;
    const tone: Tone = b.fits ? 'sea' : 'ink';
    sheet.chip(x, 0, w, h, { r: 14, reach: 24, strong: b.fits ? 0.7 : 0.36, tone });
    sheet.lines(x, -34, wrap(b.text, w - 24, 16, 2, 650), { size: 16, weight: 650, clear: false });
    sheet.text(x - w / 2 + 14, 14, 'before', { size: 13, tone: 'soft', anchor: 'start', clear: false });
    sheet.text(x + w / 2 - 14, 14, b.before, { size: 14, mono: true, anchor: 'end', clear: false, tone: b.fits ? 'ink' : 'soft' });
    sheet.text(x - w / 2 + 14, 40, 'own', { size: 13, tone: 'soft', anchor: 'start', clear: false });
    sheet.text(x + w / 2 - 14, 40, b.own, { size: 14, weight: 680, mono: true, anchor: 'end', clear: false });
    if (touched) sheet.text(x, h / 2 + 24, 'changed later', { size: 14, weight: 640 });
    if (i === 0) return;
    const [from, to] = [x - w / 2 - gap + 8, x - w / 2 - 8];
    if (b.fits) sheet.row([[from, 14], [to, 14]], { size: 0.62, tone: 'sea', flow: true });
    else { sheet.row([[from, 14], [from + 14, 14]], { size: 0.4, tone: 'soft' }); sheet.row([[to - 14, 14], [to, 14]], { size: 0.4, tone: 'soft' }); if (all[i - 1].fits || i - 1 === at) for (const d of [-6, 0, 6]) { sheet.dot((from + to) / 2 + d, 14 + d, 0.9); if (d !== 0) sheet.dot((from + to) / 2 + d, 14 - d, 0.9); } }
  }));
  const mid = ((all.length - 1) * (w + gap)) / 2;
  const bad = all.filter((b) => !b.fits).length;
  sheet.part(() => sheet.text(mid, h / 2 + 58, bad === 0 ? 'Every block carries the fingerprint of the one before' : `${bad === 1 ? 'One block no longer fits' : `${bad} blocks no longer fit`}, so the change shows`, { size: 17, weight: 630 }));
  return sheet;
}
