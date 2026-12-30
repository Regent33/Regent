// What leads to what: a flow of steps, and a machine of states.
import { bezier, width, wrap } from './lines';
import { between, type Box, columns, type Edge, place, type Thing } from './place';
import { type At, Sheet, type Tone } from './press';

const LINE = 21;

function wire(sheet: Sheet, at: Map<string, Box>, e: Edge, via: readonly string[], back: boolean, down: boolean, tone: Tone, floor: number): void {
  const [a, b] = [at.get(e.from)!, at.get(e.to)!];
  let line: At[];
  if (e.from === e.to)
    line = bezier([a.x - 18, a.y - a.h / 2], [a.x - 60, a.y - a.h / 2 - 90], [a.x + 60, a.y - a.h / 2 - 90], [a.x + 18, a.y - a.h / 2], 60);
  else if (back) {
    // Home again, under everything.
    line = down ? bezier([a.x, a.y], [floor, a.y], [floor, b.y], [b.x, b.y], 90) : bezier([a.x, a.y], [a.x, floor], [b.x, floor], [b.x, b.y], 90);
  } else {
    const stops = [a, ...via.map((v) => at.get(v)!), b];
    line = stops.slice(1).flatMap((q, i) => {
      const p = stops[i];
      const [mx, my] = [(p.x + q.x) / 2, (p.y + q.y) / 2];
      const [sx, sy] = [i === 0 && !down ? p.x + p.w / 2 : p.x, i === 0 && down ? p.y + p.h / 2 : p.y];
      const [tx, ty] = [i === stops.length - 2 && !down ? q.x - q.w / 2 : q.x, i === stops.length - 2 && down ? q.y - q.h / 2 : q.y];
      return down ? bezier([sx, sy], [sx, my], [tx, my], [tx, ty], 40) : bezier([sx, sy], [mx, sy], [mx, ty], [tx, ty], 40);
    });
  }
  const seen = between(line, a, b);
  if (seen.length < 2) return;
  sheet.row(seen, { arrow: true, tone, size: 0.36 });
  if (e.label !== undefined) {
    const mid = seen[Math.floor(seen.length / 2)];
    sheet.lines(mid[0], mid[1], wrap(e.label, 118, 14, 3), { size: 14, tone: 'soft' }, 1.2);
  }
}

export const sized = (nodes: readonly Thing[], max = 150) =>
  new Map(
    nodes.map((n) => {
      const lines = wrap(n.label, max, 17);
      return [n.id, { lines, w: Math.max(...lines.map((l) => width(l, 17))) + 40, h: lines.length * LINE + 24 }] as const;
    }),
  );

export function card(sheet: Sheet, b: Box, lines: readonly string[], fill?: Tone): void {
  sheet.chip(b.x, b.y, b.w, b.h, { r: b.r, ...(fill ? { fill } : {}) });
  sheet.lines(b.x, b.y, lines, { tone: fill ? 'paper' : 'ink', clear: false, weight: fill ? 620 : 560 });
}

/** A plain chain, longer than a line, goes on in the next one, back and forth. */
function chain(nodes: readonly Thing[], edges: readonly Edge[]): boolean {
  return nodes.length > 5 && edges.length === nodes.length - 1 && edges.every((e, i) => e.from === nodes[i].id && e.to === nodes[i + 1].id);
}

export function flow(nodes: readonly Thing[], edges: readonly Edge[], { finals = [] as readonly string[], begin = false, room = 1100 } = {}): Sheet {
  const sheet = new Sheet();
  const size = sized(nodes);
  let at: Map<string, Box>;
  let ways: (e: Edge) => void;
  if (chain(nodes, edges) && !begin) {
    const wide = Math.max(...[...size.values()].map((s) => s.w));
    const most = Math.max(2, Math.floor((room * 1.12 + 84) / (wide + 84)));
    const per = Math.min(most, nodes.length <= 8 ? Math.ceil(nodes.length / 2) : nodes.length <= 12 ? 4 : 5);
    const [colW, rowH] = [wide + 84, Math.max(...[...size.values()].map((s) => s.h)) + 78];
    at = new Map(
      nodes.map((n, i) => {
        const row = Math.floor(i / per);
        const k = row % 2 === 0 ? i % per : per - 1 - (i % per);
        const s = size.get(n.id)!;
        return [n.id, { x: k * colW, y: row * rowH, w: s.w, h: s.h, r: Math.min(s.h / 2, 24) }];
      }),
    );
    ways = (e) => {
      const [a, b] = [at.get(e.from)!, at.get(e.to)!];
      const line = Array.from({ length: 60 }, (_, i): At => [a.x + ((b.x - a.x) * i) / 59, a.y + ((b.y - a.y) * i) / 59]);
      sheet.row(between(line, a, b), { arrow: true, size: 0.36 });
      if (e.label !== undefined)
        sheet.lines((a.x + b.x) / 2, (a.y + b.y) / 2 - (a.y === b.y ? 22 : 0), wrap(e.label, 80, 13, 2), { size: 13, tone: 'soft' }, 1.2);
    };
  } else {
    const { col } = columns(nodes, edges);
    const words = edges.some((e) => e.label !== undefined);
    const lay = (d: boolean) => place(nodes, edges, size, d, d ? [words ? 84 : 66, 56] : [words ? 150 : 92, 44]);
    let [down, put] = [false, lay(false)];
    // Too wide for where it stands: it runs down instead.
    if (Math.max(...col.values()) > 4 || Math.max(...[...put.at.values()].map((b) => b.x + b.w / 2)) > room * 1.12) [down, put] = [true, lay(true)];
    at = put.at;
    const all = [...at.values()];
    const floor = down ? Math.max(...all.map((b) => b.x + b.w / 2)) + 110 : Math.max(...all.map((b) => b.y + b.h / 2)) + 110;
    ways = (e) => wire(sheet, at, e, put.vias.get(e) ?? [], put.back.has(e), down, put.back.has(e) ? 'sea' : 'ink', floor);
  }
  const feeds = new Set(edges.filter((e) => e.from !== e.to).map((e) => e.to));
  const leads = new Set(edges.filter((e) => e.from !== e.to).map((e) => e.from));
  const first = nodes.find((n) => !feeds.has(n.id)) ?? nodes[0];
  const ends =
    finals.length > 0
      ? finals
      : nodes
          .filter((n) => !leads.has(n.id))
          .slice(0, 1)
          .map((n) => n.id);
  for (const n of nodes) {
    sheet.part(() => {
      const b = at.get(n.id)!;
      const end = ends.includes(n.id) && n !== first;
      if (begin && n === first) {
        // Where it starts.
        sheet.disc(b.x - b.w / 2 - 66, b.y, 13, { soft: 6 });
        sheet.row(
          [
            [b.x - b.w / 2 - 50, b.y],
            [b.x - b.w / 2 - 22, b.y],
          ],
          { arrow: true },
        );
      }
      card(sheet, b, size.get(n.id)!.lines, begin ? (end ? 'sea' : undefined) : n === first ? 'ink' : end ? 'sea' : undefined);
      for (const e of edges) if (e.from === n.id) ways(e);
    });
  }
  return sheet;
}
