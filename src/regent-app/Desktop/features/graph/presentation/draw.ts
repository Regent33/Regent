// Paints the memory graph in dots: links as rows of them, then each memory as
// a ball, then the names that fit. The page behind is dotted paper, so the
// canvas stays clear where nothing is drawn. Drawing only, given a camera, the
// live layout and how bright each memory is right now. It says whether anything
// is still fading in, so the stage draws again.
import type { GraphEdge } from '@/features/graph/domain/memory';
import { kindColor, kindGlyph } from '@/features/graph/domain/kinds';
import type { LayoutNode } from '@/features/graph/viewmodels/useForceLayout';
import type { Camera } from './camera';
import { LabelGrid, LINE_H, wrapName } from './labels';
import { ballPath, dotted } from './dotted';

/** The App's own colours, read off the page (canvas cannot use CSS variables). */
export interface Theme {
  readonly dark: boolean;
  readonly page: string;
  readonly ink: string;
  readonly muted: string;
  readonly accent: string;
}

export interface Scene {
  readonly ctx: CanvasRenderingContext2D;
  readonly width: number;
  readonly height: number;
  readonly dpr: number;
  readonly cam: Camera;
  readonly theme: Theme;
  readonly nodes: readonly LayoutNode[];
  readonly edges: readonly GraphEdge[];
  readonly index: ReadonlyMap<string, number>;
  /** Nodes by how well connected they are, the order names are offered in. */
  readonly ranked: readonly number[];
  /** Per node, 0 (faded back) to 1. */
  readonly bright: Float32Array;
  /** Per node, how far its name has faded in; moved along here. */
  readonly named: Float32Array;
  /** Per node, how much it has grown under the pointer, 0 to 1. */
  readonly grown: Float32Array;
  /** The memory everything lit up belongs to: its links are drawn in teal. */
  readonly center: number;
  readonly selected: number;
  /** How far the rest has faded back, 0 to 1. */
  readonly spot: number;
  /** How far a fade moves this frame, 0 to 1. */
  readonly ease: number;
}

const FONT = '"Archivo", "Segoe UI", system-ui, sans-serif';
const NAME = `500 12px ${FONT}`;
const NAME_W = 132;
const GROW_MS = 760;

/** When each graph was first drawn: its dots grow out of the paper, from the
 * middle outwards, as the pictures behind the other pages do. */
const born = new WeakMap<readonly LayoutNode[], number>();
let grow = 1;
const risen = (s: Scene, x: number, y: number): number => {
  if (grow === 1) return 1;
  const wait = Math.min(1, Math.hypot(x - s.width / 2, y - s.height / 2) / (Math.hypot(s.width, s.height) / 2));
  return 1 - (1 - Math.min(1, Math.max(0, (grow - wait * 0.55) / 0.45))) ** 3;
};

/** Dots grow slower than the space between them, so zooming in makes room for
 * names. Hit-testing uses the same size. */
export const dotRadius = (radius: number, k: number): number => Math.max(3.5, radius * (k < 1 ? k : Math.sqrt(k)));

const wrapped = new Map<string, string[]>();
const widths = new Map<string, number>();
/** Names measured before the App's font arrived are measured again. */
export const forgetNames = (): void => {
  wrapped.clear();
  widths.clear();
};

function linesOf(ctx: CanvasRenderingContext2D, name: string, lines: number): string[] {
  const key = `${lines} ${name}`;
  let out = wrapped.get(key);
  if (out === undefined) {
    out = wrapName(name, NAME_W, lines, (text) => ctx.measureText(text).width);
    for (const line of out) widths.set(line, ctx.measureText(line).width);
    wrapped.set(key, out);
  }
  return out;
}

function links(s: Scene): void {
  const { ctx, cam, edges, index, nodes, theme } = s;
  const line = (from: string, to: string) => {
    const a = nodes[index.get(from)!];
    const b = nodes[index.get(to)!];
    ctx.moveTo(a.x * cam.k + cam.x, a.y * cam.k + cam.y);
    ctx.lineTo(b.x * cam.k + cam.x, b.y * cam.k + cam.y);
  };
  const mine = s.center < 0 ? undefined : nodes[s.center].id;
  dotted(ctx, 2.1, 5);
  ctx.strokeStyle = theme.muted;
  // The more links there are, the quieter each one: they are the background.
  ctx.globalAlpha = Math.min(0.8, Math.max(0.34, 0.9 - edges.length / 1600)) * (1 - 0.62 * s.spot) * grow;
  ctx.beginPath();
  for (const e of edges) line(e.src, e.dst);
  ctx.stroke();
  if (mine !== undefined) {
    // Its own links light up from the memory outwards.
    dotted(ctx, 2.8, 6.5);
    ctx.lineDashOffset = -20 * s.spot;
    ctx.strokeStyle = theme.accent;
    ctx.globalAlpha = s.spot;
    ctx.beginPath();
    for (const e of edges) if (e.src === mine || e.dst === mine) line(mine, e.src === mine ? e.dst : e.src);
    ctx.stroke();
  }
  ctx.setLineDash([]);
  ctx.lineDashOffset = 0;
}

function dot(s: Scene, i: number): void {
  const { ctx, cam, theme } = s;
  const n = s.nodes[i];
  const x = n.x * cam.k + cam.x;
  const y = n.y * cam.k + cam.y;
  const r = dotRadius(n.radius, cam.k) * (1 + 0.16 * s.grown[i]) * risen(s, x, y);
  if (r < 0.5 || x < -r - 9 || y < -r - 9 || x > s.width + r + 9 || y > s.height + r + 9) return;
  // The paper stays clear around a ball, and so do its links and neighbours.
  ctx.globalAlpha = 1;
  ctx.fillStyle = theme.page;
  ctx.beginPath();
  ctx.arc(x, y, r + (i === s.selected ? 9 : 2), 0, Math.PI * 2);
  ctx.fill();
  if (i === s.selected) {
    const ring = r + 6;
    dotted(ctx, 3, (2 * Math.PI * ring) / Math.round((2 * Math.PI * ring) / 6.4));
    ctx.strokeStyle = theme.ink;
    ctx.beginPath();
    ctx.arc(x, y, ring, 0, Math.PI * 2);
    ctx.stroke();
    ctx.setLineDash([]);
  }
  // What fades back gets smaller dots, the way print makes a lighter grey.
  const { [i]: bright } = s.bright;
  ctx.globalAlpha = 0.34 + 0.66 * bright;
  ctx.fillStyle = kindColor(n.kind, theme.dark);
  ctx.translate(x, y);
  ctx.fill(ballPath(r, 0.42 + 0.58 * bright));
  if (r >= 7.5 && bright > 0.02) {
    ctx.globalAlpha = bright;
    ctx.fillStyle = theme.page;
    ctx.font = `600 ${Math.round(r * 0.92)}px ${FONT}`;
    ctx.fillText(kindGlyph(n.kind), r * 0.13, r * 0.18);
  }
  ctx.translate(-x, -y);
}

/** How many of the best connected memories are named whatever is around them,
 * so even a crowded graph says what each part of it is about. */
const landmarks = (count: number): number => Math.min(14, Math.ceil(Math.sqrt(count) / 1.4));

/** The title, the key and the cards lie over the graph. A name under one of
 * them would be cut off, so their room is taken from the start. */
function takeCovered(canvas: HTMLCanvasElement, grids: readonly LabelGrid[]): void {
  const from = canvas.getBoundingClientRect();
  for (const el of canvas.parentElement!.querySelectorAll('[data-over-graph]')) {
    const box = el.getBoundingClientRect();
    for (const grid of grids) grid.fill(-2, box.x - from.x, box.y - from.y, box.width, box.height);
  }
}

function names(s: Scene, grid: LabelGrid): boolean {
  const { ctx, cam, nodes, theme } = s;
  ctx.font = NAME;
  ctx.lineJoin = 'round';
  ctx.lineWidth = 6;
  ctx.strokeStyle = theme.page;
  let fading = false;
  // Around one memory every name matters alike, so there are no landmarks.
  let left = s.center < 0 ? landmarks(nodes.length) : 0;
  const placed = new LabelGrid(s.width, s.height);
  takeCovered(ctx.canvas, [grid, placed]);
  const first = new Set([s.selected, s.center].filter((i) => i >= 0));
  // A set, so the selected memory comes first and only once.
  for (const i of new Set([...first, ...s.ranked])) {
    const main = first.has(i);
    const n = nodes[i];
    const x = n.x * cam.k + cam.x;
    const y = n.y * cam.k + cam.y;
    const lines = linesOf(ctx, n.name, main ? 3 : 2);
    const tall = lines.length * LINE_H;
    let top = y + dotRadius(n.radius, cam.k) * (1 + 0.16 * s.grown[i]) + (i === s.selected ? 9 : 4);
    let mark = false;
    let show = false;
    if ((s.bright[i] > 0.5 || main) && x > 0 && x < s.width && y > 0 && y < s.height) {
      const wide = Math.max(...lines.map((line) => widths.get(line) ?? 0)) + 6;
      // A landmark keeps well clear of every other name, but may cover a dot.
      mark = main || (left > 0 && placed.claim(i, x - wide / 2 - 40, top - 24, wide + 80, tall + 48));
      show = mark || grid.claim(i, x - wide / 2, top, wide, tall);
      const above = 2 * y - top - tall;
      if (!show && grid.claim(i, x - wide / 2, above, wide, tall)) {
        show = true;
        top = above;
      }
      if (mark) {
        left -= 1;
        grid.fill(i, x - wide / 2, top, wide, tall);
      }
      if (show) placed.fill(i, x - wide / 2, top, wide, tall);
    }
    const to = show ? 1 : 0;
    s.named[i] += (to - s.named[i]) * s.ease;
    if (Math.abs(to - s.named[i]) < 0.02) s.named[i] = to;
    else fading = true;
    if (s.named[i] === 0) continue;
    ctx.globalAlpha = s.named[i] * risen(s, x, y);
    ctx.fillStyle = mark ? theme.ink : theme.muted;
    lines.forEach((line, row) => {
      ctx.strokeText(line, x, top + LINE_H * (row + 0.5));
      ctx.fillText(line, x, top + LINE_H * (row + 0.5));
    });
  }
  return fading;
}

/** Draws one picture; true while a name is still fading in or out. */
export function drawScene(s: Scene): boolean {
  const { ctx, cam, nodes } = s;
  ctx.setTransform(s.dpr, 0, 0, s.dpr, 0, 0);
  ctx.clearRect(0, 0, s.width, s.height);
  ctx.textAlign = 'center';
  ctx.textBaseline = 'middle';
  const start = born.get(nodes) ?? performance.now();
  born.set(nodes, start);
  // An ease of 1 is reduced motion: everything is simply there.
  grow = s.ease === 1 ? 1 : Math.min(1, (performance.now() - start) / GROW_MS);
  links(s);
  const grid = new LabelGrid(s.width, s.height);
  // Faded ones first, so what is lit is never underneath, and names may cross
  // them.
  for (const lit of [false, true])
    nodes.forEach((n, i) => {
      if (s.bright[i] > 0.5 !== lit) return;
      dot(s, i);
      const r = dotRadius(n.radius, cam.k);
      if (lit) grid.fill(i, n.x * cam.k + cam.x - r, n.y * cam.k + cam.y - r, 2 * r, 2 * r);
    });
  const fading = names(s, grid);
  ctx.globalAlpha = 1;
  return fading || grow < 1;
}
