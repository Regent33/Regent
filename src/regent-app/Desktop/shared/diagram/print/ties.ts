// What belongs to what: an idea and all around it, and a family tree.
import { card, sized } from './flow';
import { bezier, width, wrap } from './lines';
import { between, type Box, type Edge, type Thing } from './place';
import { type At, Sheet, type Tone } from './press';

/** The thing with the most ties in the middle, the others around it. */
export function concept(nodes: readonly Thing[], edges: readonly Edge[]): Sheet {
  const sheet = new Sheet();
  const ties = (id: string) => edges.filter((e) => e.from === id || e.to === id).length;
  const hub = [...nodes].sort((a, b) => ties(b.id) - ties(a.id))[0];
  const near = nodes.filter((n) => n !== hub && edges.some((e) => (e.from === hub.id && e.to === n.id) || (e.to === hub.id && e.from === n.id)));
  const far = nodes.filter((n) => n !== hub && !near.includes(n));
  const inner = near.length + far.length <= 8 ? [...near, ...far] : near.length === 0 ? far.slice(0, 8) : near;
  const outer = far.filter((n) => !inner.includes(n));
  const size = sized(nodes, 134);
  const at = new Map<string, Box>();
  const set = (n: Thing, x: number, y: number) => {
    const s = size.get(n.id)!;
    at.set(n.id, { x, y, w: s.w, h: s.h, r: Math.min(s.h / 2, 24) });
  };
  set(hub, 0, 0);
  const ring = (list: readonly Thing[], rx: number, ry: number, turn: number) =>
    list.forEach((n, i) => {
      const a = turn + (2 * Math.PI * i) / list.length;
      set(n, rx * Math.cos(a), ry * Math.sin(a));
    });
  const many = inner.length;
  ring(inner, 250 + Math.max(0, many - 6) * 34, 150 + Math.max(0, many - 5) * 24, -Math.PI / 2 + (many % 2 === 0 ? Math.PI / many : 0));
  // The outer ones stand beside the one they belong to.
  const [rx, ry] = [480 + Math.max(0, many - 6) * 34, 270 + Math.max(0, many - 5) * 24];
  ring(outer, rx, ry, -Math.PI / 2 + Math.PI / Math.max(1, outer.length));
  const draw = (n: Thing, fill?: Tone) => card(sheet, at.get(n.id)!, size.get(n.id)!.lines, fill);
  sheet.part(() => {
    sheet.disc(0, 0, 118, { strong: 0.3, soft: 118 });
    draw(hub, 'ink');
  });
  for (const n of [...inner, ...outer]) {
    sheet.part(() => {
      draw(n);
      for (const e of edges) {
        const other = e.from === n.id ? e.to : e.to === n.id ? e.from : undefined;
        const later =
          nodes.length > 0 &&
          other !== undefined &&
          other !== hub.id &&
          [...inner, ...outer].findIndex((m) => m.id === other) > [...inner, ...outer].indexOf(n);
        if (other === undefined || later || other === n.id) continue;
        const [a, b] = [at.get(e.from)!, at.get(e.to)!];
        const line = Array.from({ length: 80 }, (_, i): At => [a.x + ((b.x - a.x) * i) / 79, a.y + ((b.y - a.y) * i) / 79]);
        const seen = between(line, a, b);
        if (seen.length < 2) continue;
        sheet.row(seen, { arrow: true, tone: 'sea', size: 0.42 });
        const mid = seen[Math.floor(seen.length / 2)];
        if (e.label !== undefined) sheet.lines(mid[0], mid[1], wrap(e.label, 110, 14, 3), { size: 14, tone: 'soft' }, 1.2);
      }
    });
  }
  return sheet;
}

export interface Twig {
  label: string;
  children?: Twig[];
}

/** Who stands under whom, top down. */
export function tree(root: Twig): Sheet {
  const sheet = new Sheet();
  const spot = new Map<Twig, Box & { lines: string[] }>();
  // Many at its lowest level: it grows to the side instead of getting too wide.
  const leaves = (t: Twig): number => (t.children ?? []).reduce((a, c) => a + leaves(c), 0) || 1;
  const across = leaves(root) > 6;
  let next = 0;
  const lay = (t: Twig, deep: number): number => {
    const lines = wrap(t.label, 120, 16);
    const [w, h] = [Math.max(...lines.map((l) => width(l, 16))) + 36, lines.length * 20 + 22];
    const kids = (t.children ?? []).map((c) => lay(c, deep + 1));
    const step = across ? 66 : 166;
    const at = kids.length > 0 ? (kids[0] + kids[kids.length - 1]) / 2 : (next += step) - step;
    spot.set(t, { x: across ? deep * 212 : at, y: across ? at : deep * 122, w, h, r: Math.min(h / 2, 22), lines });
    return at;
  };
  lay(root, 0);
  const draw = (t: Twig, up?: Twig) => {
    sheet.part(() => {
      const b = spot.get(t)!;
      const leaf = (t.children ?? []).length === 0;
      sheet.chip(b.x, b.y, b.w, b.h, {
        r: b.r,
        strong: leaf ? 0.5 : 0.8,
        reach: leaf ? 24 : 34,
        ...(up === undefined ? { fill: 'ink' as Tone } : {}),
      });
      sheet.lines(b.x, b.y, b.lines, { size: 16, tone: up === undefined ? 'paper' : 'ink', clear: false });
      if (up === undefined) return;
      const a = spot.get(up)!;
      const line = across
        ? bezier([a.x, a.y], [(a.x + b.x) / 2 + 20, a.y], [(a.x + b.x) / 2 - 20, b.y], [b.x, b.y], 80)
        : bezier([a.x, a.y], [a.x, (a.y + b.y) / 2 + 20], [b.x, (a.y + b.y) / 2 - 20], [b.x, b.y], 80);
      sheet.row(between(line, a, b, 12, 12), { tone: 'sea', size: 0.42, flow: true });
    });
    for (const c of t.children ?? []) draw(c, t);
  };
  draw(root);
  return sheet;
}
