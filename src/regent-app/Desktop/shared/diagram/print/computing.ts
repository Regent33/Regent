// Computers explained: tables and their keys, parts of a system, branches of
// a project, lists, bits, a network that thinks, sorting while you watch, folders.
import type { MoreOf } from '../kinds';
import type { Branch } from '../read';
import { bezier, number, plate, width, wrap } from './lines';
import { between, type Edge, place } from './place';
import { type At, clamp, Sheet, type Tone } from './press';

const box = (sheet: Sheet, x: number, y: number, w: number, h: number, name: string, tone: Tone = 'ink') => {
  sheet.chip(x, y, w, h, { r: 14, strong: 0.66, reach: 26 });
  sheet.mark(`M${x - w / 2} ${y - h / 2 + 36}v-22a14 14 0 0 1 14 -14h${w - 28}a14 14 0 0 1 14 14v22z`, tone);
  sheet.text(x, y - h / 2 + 18, name, { size: 16, weight: 650, tone: 'paper', clear: false });
};

export function tables(s: MoreOf<'tables'>): Sheet {
  const sheet = new Sheet();
  const nodes = s.tables.map((t) => ({ id: t.name, label: t.name }));
  const known = new Set(nodes.map((n) => n.id));
  const links = s.links.filter((l) => known.has(l.from) && known.has(l.to) && l.from !== l.to);
  const edges: Edge[] = links.map((l) => ({ from: l.from, to: l.to }));
  const size = new Map(s.tables.map((t) => [t.name, { w: Math.max(width(t.name, 16, 650) + 40, ...t.fields.map((f) => width(f, 14) + 46), 116), h: 48 + t.fields.length * 22 }] as const));
  const { at } = place(nodes, edges, size, false, [112, 40]);
  s.tables.forEach((t) => sheet.part(() => {
    const b = at.get(t.name)!;
    box(sheet, b.x, b.y, b.w, b.h, t.name);
    t.fields.forEach((f, i) => {
      const y = b.y - b.h / 2 + 54 + i * 22;
      const key = i === 0 || /_?id$/i.test(f);
      sheet.dot(b.x - b.w / 2 + 18, y, key ? 0.95 : 0.5, key ? 'sea' : 'soft');
      sheet.text(b.x - b.w / 2 + 32, y, f, { size: 14, anchor: 'start', clear: false, weight: i === 0 ? 640 : 540 });
    });
    for (const l of links) {
      if (l.from !== t.name) continue;
      const c = at.get(l.to)!;
      const side = c.x >= b.x ? 1 : -1;
      const [p, q]: [At, At] = Math.abs(c.x - b.x) < 60 ? [[b.x, b.y + b.h / 2 + 12], [c.x, c.y - c.h / 2 - 12]] : [[b.x + side * (b.w / 2 + 12), b.y], [c.x - side * (c.w / 2 + 12), c.y]];
      sheet.row(bezier(p, [(p[0] + q[0]) / 2, p[1]], [(p[0] + q[0]) / 2, q[1]], q, 50), { size: 0.42, tone: 'sea', arrow: true });
      const [one, many] = l.kind.split(/[:\-.]+/);
      sheet.text(p[0] + side * 12, p[1] - 14, one ?? '1', { size: 14, weight: 640 });
      sheet.text(q[0] - side * 16, q[1] - 16, many ?? 'n', { size: 14, weight: 640 });
    }
  }));
  return sheet;
}

export function system(s: MoreOf<'system'>): Sheet {
  const sheet = new Sheet();
  const spot = new Map<string, { x: number; y: number; w: number; h: number; r: number }>();
  const colW = Math.max(...s.groups.map((g) => Math.max(width(g.name, 16, 650), ...g.parts.map((p) => width(p, 15, 580) + 34)))) + 36;
  const gap = s.links.length > 0 ? 118 : 60;
  s.groups.forEach((g, i) => sheet.part(() => {
    const x = i * (colW + gap);
    const h = g.parts.length * 62 + 46;
    // The group: a quiet frame of dots with its name above.
    sheet.row([[x - colW / 2, -h / 2], [x + colW / 2, -h / 2], [x + colW / 2, h / 2], [x - colW / 2, h / 2], [x - colW / 2, -h / 2]], { size: 0.3, tone: 'soft' });
    sheet.text(x, -h / 2 - 20, g.name, { size: 17, weight: 660 });
    g.parts.forEach((p, k) => {
      const y = (k - (g.parts.length - 1) / 2) * 62;
      const w = width(p, 15, 580) + 34;
      spot.set(p, { x, y, w, h: 36, r: 18 });
      sheet.chip(x, y, w, 36, { reach: 14, strong: 0.62 });
      sheet.text(x, y, p, { size: 15, weight: 580, clear: false });
    });
  }));
  for (const l of s.links) sheet.part(() => {
    const [a, b] = [spot.get(l.from), spot.get(l.to)];
    if (a === undefined || b === undefined || a === b) return;
    const line = Math.abs(a.x - b.x) < 1 ? bezier([a.x, a.y], [a.x + colW * 0.62, a.y], [b.x + colW * 0.62, b.y], [b.x, b.y], 70) : bezier([a.x, a.y], [(a.x + b.x) / 2, a.y], [(a.x + b.x) / 2, b.y], [b.x, b.y], 70);
    const seen = between(line, a, b, 8, 16);
    if (seen.length < 2) return;
    sheet.row(seen, { size: 0.42, tone: 'sea', arrow: true });
    const mid = seen[Math.floor(seen.length / 2)];
    if (l.label !== '') sheet.lines(mid[0], mid[1] - 12, wrap(l.label, 96, 13, 2), { size: 13, tone: 'soft' }, 1.2);
  });
  return sheet;
}

export function git(s: MoreOf<'git'>): Sheet {
  const sheet = new Sheet();
  const lanes: string[] = [];
  const lane = (b: string) => { if (!lanes.includes(b)) lanes.push(b); return lanes.indexOf(b); };
  const step = Math.max(74, Math.min(110, 620 / s.commits.length));
  const at = s.commits.map((c, i): At => [i * step, lane(c.branch) * 78]);
  const last = (branch: string, before: number) => { for (let i = before - 1; i >= 0; i--) if (s.commits[i].branch === branch) return i; return -1; };
  s.commits.forEach((c, i) => sheet.part(() => {
    const [x, y] = at[i];
    const tone: Tone = y === 0 ? 'ink' : 'sea';
    const join = (from: number, to: Tone) => { const p = at[from]; sheet.row(p[1] === y ? [p, [x - 12, y]] : bezier(p, [p[0] + step * 0.5, p[1]], [x - step * 0.5, y], [x - 8, y], 40), { size: 0.5, tone: to, flow: true }); };
    const own = last(c.branch, i);
    if (own >= 0) join(own, tone);
    else if (i > 0) join(i - 1, tone);
    if (c.merge !== '' && lanes.includes(c.merge)) { const m = last(c.merge, i); if (m >= 0) join(m, 'sea'); }
    sheet.disc(x, y, 13, { soft: 4, tone });
    if (own < 0) sheet.text(x, y - 32, c.branch, { size: 15, weight: 660 });
    if (c.label !== '') sheet.lines(x, y + 32, wrap(c.label, step - 8, 13, 2), { size: 13, tone: 'soft' }, 1.15);
  }));
  return sheet;
}

export function array(s: MoreOf<'array'>): Sheet {
  const sheet = new Sheet();
  const w = Math.max(48, ...s.values.map((v) => width(v, 20, 640) + 26));
  s.values.forEach((v, i) => sheet.part(() => {
    const x = i * w;
    const on = s.marks.some((m) => Math.round(m.index) === i);
    if (on) sheet.mark(plate(x - w / 2 + 4, -23, w - 8, 46, 10), 'sea');
    sheet.row([[x - w / 2, -27], [x + w / 2, -27]], { size: 0.5, every: 7 });
    sheet.row([[x - w / 2, 27], [x + w / 2, 27]], { size: 0.5, every: 7 });
    for (const e of i === 0 ? [x - w / 2, x + w / 2] : [x + w / 2]) sheet.row([[e, -20], [e, 20]], { size: 0.5, every: 7 });
    sheet.text(x, 0, v, { size: 20, weight: 640, tone: on ? 'paper' : 'ink', clear: false });
    sheet.text(x, 46, String(i), { size: 13, tone: 'soft' });
  }));
  const used = new Map<number, number>();
  s.marks.forEach((m) => sheet.part(() => {
    const i = Math.round(m.index);
    if (i >= s.values.length) return;
    const up = used.get(i) ?? 0;
    used.set(i, up + 1);
    if (up === 0) sheet.row([[i * w, -78], [i * w, -38]], { size: 0.6, tone: 'sea', arrow: true });
    sheet.text(i * w, -94 - up * 20, m.label, { size: 16, weight: 640 });
  }));
  return sheet;
}

export function bits(s: MoreOf<'bits'>): Sheet {
  const sheet = new Sheet();
  const n = Math.round(s.number);
  const many = n > 4095 ? 16 : n > 255 ? 12 : 8;
  const w = many > 8 ? 42 : 66;
  for (let i = 0; i < many; i++) sheet.part(() => {
    const worth = 2 ** (many - 1 - i);
    const on = Math.floor(n / worth) % 2 === 1;
    const x = i * w + (many > 8 ? Math.floor(i / 4) * 14 : i >= 4 ? 16 : 0);
    sheet.field([x - w * 0.36, -28, x + w * 0.36, 28], () => (on ? 0.95 : 0.22), on ? 'sea' : 'soft');
    sheet.text(x, 0, on ? '1' : '0', { size: many > 8 ? 22 : 30, weight: 700 });
    sheet.text(x, 48, worth.toLocaleString('en-US'), { size: many > 8 ? 11 : 14, tone: on ? 'ink' : 'soft', weight: on ? 640 : 480 });
  });
  const parts = Array.from({ length: many }, (_, i) => 2 ** (many - 1 - i)).filter((v) => Math.floor(n / v) % 2 === 1);
  sheet.part(() => sheet.text(((many - 1) * w) / 2, 94, `${parts.length > 0 ? parts.join(' + ') : '0'} = ${n}`, { size: 21, weight: 650 }));
  return sheet;
}

/** Signals run from layer to layer, as they do when it works. */
export function neural(s: MoreOf<'neural'>): Sheet {
  const sheet = new Sheet();
  const layers = s.layers.map(Math.round);
  const [colW, rowH] = [Math.min(170, 620 / (layers.length - 1 || 1)), 52];
  const at = (l: number, i: number): At => [l * colW, (i - (layers[l] - 1) / 2) * rowH];
  layers.forEach((n, l) => sheet.part(() => {
    if (l > 0) {
      const ways: { a: At; b: At; k: number }[] = [];
      for (let i = 0; i < layers[l - 1]; i++) for (let j = 0; j < n; j++) {
        const [a, b] = [at(l - 1, i), at(l, j)];
        const k = ((i * 7 + j * 13 + l * 5) % 10) / 10;
        ways.push({ a, b, k });
        const long = Math.hypot(b[0] - a[0], b[1] - a[1]);
        const [ux, uy] = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
        sheet.row([[a[0] + ux * 20, a[1] + uy * 20], [b[0] - ux * 20, b[1] - uy * 20]], { size: 0.12 + 0.18 * k, tone: 'soft', every: 9 });
      }
      sheet.live([at(l - 1, 0)[0], -10, l * colW, 10], (t, pen) => { for (const { a, b, k } of ways) { const q = (t * 0.55 - l * 0.33 + k) % 1; if (q > 0.08 && q < 0.92 && k > 0.35) pen(a[0] + (b[0] - a[0]) * q, a[1] + (b[1] - a[1]) * q, 0.75, 'sea'); } });
    }
    for (let i = 0; i < n; i++) sheet.disc(...at(l, i), 15, { soft: 5, tone: l === 0 || l === layers.length - 1 ? 'sea' : 'ink' });
    if (s.names[l] !== undefined) sheet.lines(l * colW, ((Math.max(...layers) - 1) / 2) * rowH + 46, wrap(s.names[l], colW - 12, 15, 2, 620), { size: 15, weight: 620 });
  }));
  return sheet;
}

/** The columns change places by themselves until they stand in order, again and again. */
export function sorting(s: MoreOf<'sorting'>): Sheet {
  const sheet = new Sheet();
  const [w, H, top] = [Math.min(46, 620 / s.values.length), 220, Math.max(...s.values, 1e-9)];
  // Every state on the way, with the pair that is looked at.
  const states: { order: number[]; pair: readonly [number, number]; swap: boolean }[] = [];
  const order = s.values.map((_, i) => i);
  for (let end = order.length - 1; end > 0; end--) for (let i = 0; i < end; i++) {
    const swap = s.values[order[i]] > s.values[order[i + 1]];
    states.push({ order: [...order], pair: [i, i + 1], swap });
    if (swap) [order[i], order[i + 1]] = [order[i + 1], order[i]];
  }
  states.push({ order: [...order], pair: [-1, -1], swap: false });
  const beat = clamp(14 / states.length, 0.12, 0.55);
  const all = states.length * beat + 2.4;
  sheet.part(() => {
    sheet.row([[-w / 2, 12], [(s.values.length - 0.5) * w, 12]], { size: 0.4, tone: 'soft' });
    sheet.live([-w / 2, -H - 8, (s.values.length - 0.5) * w, 8], (t, pen) => {
      const now = (t % all) / beat;
      const st = states[Math.min(states.length - 1, Math.floor(now))];
      const k = st.swap ? (1 - Math.cos(Math.PI * clamp((now % 1) * 1.25))) / 2 : 0;
      st.order.forEach((v, i) => {
        const on = i === st.pair[0] || i === st.pair[1];
        const x = (i + (i === st.pair[0] ? k : i === st.pair[1] ? -k : 0)) * w;
        const tone: Tone = on || st.pair[0] < 0 ? 'sea' : 'ink';
        const h = Math.max(6, (s.values[v] / top) * H);
        for (let y = 0; y <= h; y += 8) for (let a = -w / 2 + 8; a <= w / 2 - 8; a += 8) pen(x + a, -y, 0.42 + 0.5 * (y / h), tone);
      });
    });
  });
  sheet.part(() => sheet.text(((s.values.length - 1) * w) / 2, 44, `Always two neighbours: ${states.length - 1} looks until ${number(Math.min(...s.values))} to ${number(top)} stand in order`, { size: 15, tone: 'soft' }));
  return sheet;
}

export function files({ root }: MoreOf<'files'>): Sheet {
  const sheet = new Sheet();
  const rowH = 32;
  let row = 0;
  const walk = (b: Branch, deep: number, up?: At) => {
    const [x, y] = [deep * 34, row++ * rowH];
    const folder = b.children.length > 0 || deep === 0 || b.label.endsWith('/');
    sheet.part(() => {
      if (up !== undefined) sheet.row([[up[0], up[1] + 14], [up[0], y], [x - 12, y]], { size: 0.3, tone: 'soft', flow: true });
      if (folder) for (let a = 0; a <= 16; a += 5.4) for (let c = -5; c <= 6; c += 5.4) sheet.dot(x + a, y + c, 0.66, 'sea');
      else sheet.dot(x + 4, y, 0.95);
      sheet.text(x + (folder ? 30 : 18), y, b.label, { size: 16, weight: folder ? 650 : 520, anchor: 'start' });
    });
    for (const c of b.children) walk(c, deep + 1, [x + 8, y]);
  };
  walk(root, 0);
  return sheet;
}
