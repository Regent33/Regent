// The picture's state between frames: the camera and where it is heading, what
// is lit, and what is under the pointer. It draws when something changed and
// not otherwise: a graph at rest, or a hidden window, costs no frames at all.
import type { ForceLayout, LayoutNode } from '@/features/graph/viewmodels/useForceLayout';
import { type Camera, type Insets, fitToContent, freeCenter, screenToWorld, zoomAt } from './camera';
import { dotRadius, drawScene, forgetNames, type Theme } from './draw';

/** What stays bright while the rest fades back; undefined lights everything. */
export type Lit = ReadonlySet<string> | undefined;

const FOCUS_K = 1.7; // and an opened one, with its links, never closer than this
const FIT_K = 1.45; // a handful of memories is never framed closer than this
const DROP = 40; // room under the lowest dot for its name

export class GraphStage {
  private readonly ctx: CanvasRenderingContext2D;
  private readonly index: ReadonlyMap<string, number>;
  private readonly ranked: number[];
  private readonly neighbours: ReadonlyMap<string, ReadonlySet<string>>;
  private readonly bright: Float32Array;
  private readonly named: Float32Array;
  private readonly grown: Float32Array;
  private cam: Camera = { x: 0, y: 0, k: 1 };
  private goal: Camera = this.cam;
  private size = { w: 0, h: 0, dpr: 1 };
  private spot = 0;
  private raf = 0;
  private last = 0;
  private theme?: Theme;
  private inset: Insets = { top: 0, right: 0, bottom: 0, left: 0 };
  private lit: Lit;
  private selected?: string;
  private hovered?: string;
  /** The last memory everything lit belonged to, kept while its links fade. */
  private center = -1;
  /** Once someone pans, zooms or drags, the picture stops framing itself. */
  private owned = false;

  constructor(
    private readonly canvas: HTMLCanvasElement,
    private readonly layout: ForceLayout,
    private readonly still: boolean,
  ) {
    this.ctx = canvas.getContext('2d')!;
    const { nodes, edges, sim } = layout;
    this.index = new Map(nodes.map((n, i) => [n.id, i]));
    this.ranked = nodes.map((_, i) => i).sort((a, b) => nodes[b].degree - nodes[a].degree);
    const near = new Map(nodes.map((n) => [n.id, new Set([n.id])]));
    for (const e of edges) {
      near.get(e.src)!.add(e.dst);
      near.get(e.dst)!.add(e.src);
    }
    this.neighbours = near;
    this.bright = new Float32Array(nodes.length).fill(1);
    this.named = new Float32Array(nodes.length);
    this.grown = new Float32Array(nodes.length);
    sim.on('tick.stage', this.onTick);
    document.addEventListener('visibilitychange', this.invalidate);
    void document.fonts.load('500 12px Archivo').then(() => {
      forgetNames();
      this.invalidate();
    });
  }

  destroy(): void {
    cancelAnimationFrame(this.raf);
    this.layout.sim.on('tick.stage', null);
    document.removeEventListener('visibilitychange', this.invalidate);
  }

  readonly invalidate = (): void => {
    if (this.raf === 0 && !document.hidden) this.raf = requestAnimationFrame(this.frame);
  };

  private readonly onTick = (): void => {
    if (!this.owned && this.selected === undefined) this.fit();
    this.invalidate();
  };

  private readonly frame = (now: number): void => {
    this.raf = 0;
    const { w, h, dpr } = this.size;
    if (w === 0 || h === 0 || this.theme === undefined) return;
    // Frame time, but never the pause since the last picture.
    const dt = Math.min(34, now - this.last);
    this.last = now;
    const pull = (tau: number) => (this.still ? 1 : 1 - Math.exp(-dt / tau));
    let moving = this.moveCamera(pull(85));

    const lit = this.litNow();
    const ease = pull(70);
    const toward = (list: Float32Array, i: number, to: number) => {
      const gap = to - list[i];
      list[i] = Math.abs(gap) < 0.01 ? to : list[i] + gap * ease;
      if (list[i] !== to) moving = true;
    };
    this.layout.nodes.forEach((n, i) => {
      toward(this.bright, i, lit === undefined || lit.has(n.id) ? 1 : 0);
      toward(this.grown, i, n.id === this.hovered ? 1 : 0);
    });
    const spot = lit === undefined ? 0 : 1;
    this.spot = Math.abs(spot - this.spot) < 0.01 ? spot : this.spot + (spot - this.spot) * ease;
    if (this.spot !== spot) moving = true;

    const fading = drawScene({
      ctx: this.ctx, width: w, height: h, dpr, cam: this.cam, theme: this.theme,
      nodes: this.layout.nodes, edges: this.layout.edges, index: this.index, ranked: this.ranked,
      bright: this.bright, named: this.named, grown: this.grown,
      center: this.center, selected: this.at(this.selected), spot: this.spot, ease,
    });
    if (moving || fading) this.invalidate();
  };

  private moveCamera(ease: number): boolean {
    const { cam, goal } = this;
    const near = Math.abs(goal.x - cam.x) + Math.abs(goal.y - cam.y) < 0.4 && Math.abs(goal.k / cam.k - 1) < 0.001;
    this.cam = near
      ? goal
      : { x: cam.x + (goal.x - cam.x) * ease, y: cam.y + (goal.y - cam.y) * ease, k: cam.k + (goal.k - cam.k) * ease };
    return !near;
  }

  private at(id: string | undefined): number {
    return id === undefined ? -1 : (this.index.get(id) ?? -1);
  }

  /** What is under the pointer wins, then a search or a kind, then the
   * selected memory; each with whatever it is linked to. */
  private litNow(): Lit {
    const id = this.hovered ?? (this.lit === undefined ? this.selected : undefined);
    const near = id === undefined ? undefined : this.neighbours.get(id);
    if (near !== undefined) this.center = this.at(id);
    else if (this.lit !== undefined || this.spot === 0) this.center = -1;
    return near ?? this.lit;
  }

  setTheme(theme: Theme): void {
    this.theme = theme;
    this.invalidate();
  }

  show(selected: string | undefined, lit: Lit): void {
    const closed = this.selected !== undefined && selected === undefined;
    this.selected = selected;
    this.lit = lit;
    if (closed) this.reframe();
    this.invalidate();
  }

  /** Back to the selected memory, or the whole graph, unless someone moved it. */
  private reframe(): void {
    if (this.owned) return;
    if (this.selected === undefined) this.fit();
    else this.focusOn(this.selected);
  }

  hover(id: string | undefined): void {
    if (id === this.hovered) return;
    this.hovered = id;
    this.invalidate();
  }

  resize(w: number, h: number): void {
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    const first = this.size.w === 0;
    this.size = { w, h, dpr };
    this.canvas.width = Math.round(w * dpr);
    this.canvas.height = Math.round(h * dpr);
    this.reframe();
    // The first picture is framed already, and a resize must not swim.
    if (first || !this.owned) this.cam = this.goal;
    this.invalidate();
  }

  /** The part of the view a panel leaves free; the picture is kept inside it. */
  setInset(inset: Insets): void {
    this.inset = inset;
    this.reframe();
    this.invalidate();
  }

  /** Frame everything, and go back to framing itself. */
  fit(): void {
    const { w, h } = this.size;
    if (w === 0 || h === 0) return;
    this.owned = false;
    this.goal = fitToContent(this.layout.nodes, w, h, this.room(), FIT_K);
    this.invalidate();
  }

  /** Frame a memory together with everything it is linked to. */
  focusOn(id: string): void {
    const near = this.neighbours.get(id);
    const { w, h } = this.size;
    if (near === undefined || w === 0 || h === 0) return;
    this.goal = fitToContent(this.layout.nodes.filter((n) => near.has(n.id)), w, h, this.room(), FOCUS_K);
    this.invalidate();
  }

  private room(): Insets {
    return { ...this.inset, bottom: this.inset.bottom + DROP };
  }

  zoom(factor: number, x?: number, y?: number): void {
    const at = freeCenter(this.size.w, this.size.h, this.inset);
    this.owned = true;
    this.goal = zoomAt(this.goal, x ?? at.x, y ?? at.y, factor);
    this.invalidate();
  }

  /** Follows the hand exactly, so the camera jumps to its goal. */
  pan(dx: number, dy: number): void {
    this.owned = true;
    this.goal = { ...this.goal, x: this.goal.x + dx, y: this.goal.y + dy };
    this.cam = { ...this.cam, x: this.cam.x + dx, y: this.cam.y + dy };
    this.invalidate();
  }

  nodeAt(sx: number, sy: number): LayoutNode | undefined {
    let best: LayoutNode | undefined;
    let bestGap = 5; // px of grace around a dot
    for (const n of this.layout.nodes) {
      const gap = Math.hypot(n.x * this.cam.k + this.cam.x - sx, n.y * this.cam.k + this.cam.y - sy) - dotRadius(n.radius, this.cam.k);
      if (gap < bestGap) {
        best = n;
        bestGap = gap;
      }
    }
    return best;
  }

  /** Pin a grabbed memory under the pointer; its links pull the rest along. */
  drag(node: LayoutNode, sx: number, sy: number): void {
    const w = screenToWorld(this.cam, sx, sy);
    this.owned = true;
    node.fx = w.x;
    node.fy = w.y;
    if (this.layout.sim.alphaTarget() === 0) this.layout.sim.alphaTarget(0.3).restart();
  }

  release(node: LayoutNode): void {
    node.fx = null;
    node.fy = null;
    this.layout.sim.alphaTarget(0);
  }
}
