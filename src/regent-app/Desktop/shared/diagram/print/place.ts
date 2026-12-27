// Where boxes stand that lead to each other, in columns or in rows, with long
// ways led around what stands between.
import { outside } from './lines';
import type { At } from './press';

export type Thing = { id: string; label: string };

export type Edge = { from: string; to: string; label?: string };

export interface Box {
  x: number;
  y: number;
  w: number;
  h: number;
  r: number;
}

/** Where a line from inside a box, going to `to`, is `gap` outside of it. */
function leave(b: Box, to: At, gap: number): At {
  const long = Math.hypot(to[0] - b.x, to[1] - b.y) || 1;
  for (let k = 0; k <= long; k += 2) {
    const at: At = [b.x + ((to[0] - b.x) * k) / long, b.y + ((to[1] - b.y) * k) / long];
    if (outside(at[0], at[1], b.x, b.y, b.w, b.h, b.r) >= gap) return at;
  }
  return to;
}

/** The part of a line that lies outside both of its boxes. */
export const between = (line: At[], a: Box, b: Box, from = 10, to = 22): At[] =>
  line.filter(([x, y]) => outside(x, y, a.x, a.y, a.w, a.h, a.r) >= from && outside(x, y, b.x, b.y, b.w, b.h, b.r) >= to);

/** Which column each thing stands in: after all that lead to it. Ways back don't count. */
export function columns(nodes: readonly Thing[], edges: readonly Edge[]): { col: Map<string, number>; back: Set<Edge> } {
  const back = new Set<Edge>();
  const state = new Map<string, 1 | 2>();
  const visit = (id: string) => {
    state.set(id, 1);
    for (const e of edges) {
      if (e.from !== id) continue;
      if (state.get(e.to) === 1) back.add(e);
      else if (!state.has(e.to)) visit(e.to);
    }
    state.set(id, 2);
  };
  const fed = new Set(edges.filter((e) => e.from !== e.to).map((e) => e.to));
  for (const n of [...nodes.filter((n) => !fed.has(n.id)), ...nodes]) if (!state.has(n.id)) visit(n.id);
  const col = new Map(nodes.map((n) => [n.id, 0]));
  for (let round = 0; round < nodes.length; round++) {
    for (const e of edges) if (!back.has(e)) col.set(e.to, Math.max(col.get(e.to)!, col.get(e.from)! + 1));
  }
  return { col, back };
}

/** Places boxes in columns, long ways led around what stands between. */
export function place(nodes: readonly Thing[], edges: readonly Edge[], size: Map<string, { w: number; h: number }>, down: boolean, gaps: At) {
  const { col, back } = columns(nodes, edges);
  type Slot = { id: string; w: number; h: number };
  const ranks: Slot[][] = Array.from({ length: Math.max(...col.values()) + 1 }, () => []);
  for (const n of nodes) ranks[col.get(n.id)!].push({ id: n.id, ...size.get(n.id)! });
  const vias = new Map<Edge, string[]>();
  const links: [string, string][] = [];
  edges.forEach((e, i) => {
    if (back.has(e) || e.from === e.to) return;
    const path = [e.from];
    for (let c = col.get(e.from)! + 1; c < col.get(e.to)!; c++) {
      const id = `via-${i}-${c}`;
      ranks[c].push({ id, w: 26, h: 26 });
      path.push(id);
    }
    path.push(e.to);
    vias.set(e, path.slice(1, -1));
    for (let k = 1; k < path.length; k++) links.push([path[k - 1], path[k]]);
  });
  const rankOf = new Map(ranks.flatMap((r, i) => r.map((s) => [s.id, i] as const)));
  for (let sweep = 0; sweep < 8; sweep++) {
    const order = sweep % 2 === 0 ? ranks : [...ranks].reverse();
    for (const rank of order) {
      const pull = new Map(
        rank.map((s, i) => {
          const near = links.flatMap(([a, b]) => (a === s.id && sweep % 2 === 1 ? [b] : b === s.id && sweep % 2 === 0 ? [a] : []));
          const at = near.map((id) => {
            const r = ranks[rankOf.get(id)!];
            return (r.findIndex((o) => o.id === id) + 0.5) / r.length;
          });
          return [s.id, at.length > 0 ? at.reduce((x, y) => x + y, 0) / at.length : (i + 0.5) / rank.length] as const;
        }),
      );
      rank.sort((a, b) => pull.get(a.id)! - pull.get(b.id)!);
    }
  }
  const main = (s: Slot) => (down ? s.h : s.w);
  const cross = (s: Slot) => (down ? s.w : s.h);
  const at = new Map<string, Box>();
  let along = 0;
  for (const rank of ranks) {
    const deep = Math.max(...rank.map(main));
    const wide = rank.reduce((a, s) => a + cross(s), 0) + (rank.length - 1) * gaps[1];
    let across = -wide / 2;
    for (const s of rank) {
      const [m, c] = [along + deep / 2, across + cross(s) / 2];
      at.set(s.id, { x: down ? c : m, y: down ? m : c, w: s.w, h: s.h, r: Math.min(s.h / 2, 24) });
      across += cross(s) + gaps[1];
    }
    along += deep + gaps[0];
  }
  return { at, back, vias, ranks: ranks.length };
}
