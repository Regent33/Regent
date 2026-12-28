// Geometry in dots: shapes filled with a light rain of dots, their edges as
// rows, and what matters in teal. Shape by shape, as on a whiteboard, and the
// words where none lands on another (figureText).
import { type FigureShape, type FigureSpec, fitFigure } from '../figure';
import { angleArc, labelSpot, niceStep, rightAngleMark, type XY } from '../figureLayout';
import { around, type Box, placeWords, strokeBoxes, type Word } from '../figureText';
import { width } from './lines';
import { type At, Sheet, type Tone } from './press';

const [W, H, MARGIN] = [560, 380, 40];
/** Placement ranks: words the model placed, then the axis numbers (a scale with
 * gaps reads as another scale, so labels move, not numbers), then a shape's
 * label, then a point's name. */
const RANK = { fixed: 5, label: 4, tick: 3.5, side: 3, name: 2 } as const;
const SIZE = { label: 18, angle: 17, name: 16, tick: 14, formula: 25 } as const;
/** Fills first, so lines and labels lie on top of them. */
const ORDER: Record<FigureShape['kind'], number> = { polygon: 0, circle: 1, curve: 2, segment: 3, bond: 3, angle: 4, label: 5 };
/** The axes come before every shape. */
const AXES = -1;

const inside = (x: number, y: number, all: readonly At[]): boolean => {
  let hit = false;
  for (let i = 0, j = all.length - 1; i < all.length; j = i++) {
    const [a, b] = [all[i], all[j]];
    if (a[1] > y !== b[1] > y && x < ((b[0] - a[0]) * (y - a[1])) / (b[1] - a[1]) + a[0]) hit = !hit;
  }
  return hit;
};
const number = (v: number) => String(Math.round(v * 1e4) / 1e4 || 0);

/** `k` enlarges the words of a figure that is shown small, in Regent anywhere's card. */
export function figure(spec: FigureSpec, k = 1): Sheet {
  const sheet = new Sheet();
  const fit = fitFigure(spec, { width: W, height: H }, MARGIN);
  const at = (name: string): XY => fit.toStage(spec.points[name]);
  const words: Word[] = [];
  /** Where strokes run, so words keep off them. */
  const strokes: Box[] = [];
  const along = (path: readonly XY[]) => path.slice(1).forEach((b, i) => strokes.push(...strokeBoxes(path[i], b)));
  const named = Object.values(spec.points).map(fit.toStage);
  const middle: XY = named.length > 0
    ? [named.reduce((a, p) => a + p[0], 0) / named.length, named.reduce((a, p) => a + p[1], 0) / named.length]
    : [W / 2, H / 2];
  const tone = (o: { highlight?: boolean }): Tone => (o.highlight ? 'sea' : 'ink');

  // What the shapes already say: a free label that repeats or abbreviates one
  // ("hyp" beside "hypotenuse") only doubles it.
  const said = spec.shapes.flatMap((s) => (s.kind !== 'label' && 'label' in s && s.label ? [s.label.toLowerCase()] : []));
  const repeats = (text: string) => {
    const t = text.toLowerCase().replace(/[\s.]+$/, '');
    return said.some((l) => l === t || (t.length >= 2 && l.startsWith(t)));
  };
  const free = spec.shapes.flatMap((s) => (s.kind === 'label' ? [s] : []));
  /** A point a label already names ("P (1,1)") needs no second letter. */
  const labelled = (name: string) =>
    free.some((s) => s.at === name || s.text === name || s.text.startsWith(`${name} `) || s.text.startsWith(`${name}(`));
  /** A molecule's bond stops short of its atoms' letters. */
  const written = new Map(free.flatMap((s) => (typeof s.at === 'string' ? [[s.at, s.text]] : [])));
  const sides = new Set(spec.shapes.flatMap((s) => (s.kind === 'segment' ? [[s.from, s.to].sort().join('\n')] : [])));

  /** One shape: its words now, its dots when its part is printed. */
  const plan = (s: FigureShape, group: number): (() => void) => {
    const say = (spots: readonly XY[], text: string, rank: number, size: number, more: Partial<Word> = {}) =>
      words.push({ group, spots, text, size: size * k, tone: 'ink', rank, ...more });
    switch (s.kind) {
      case 'polygon': {
        const line = s.through.map(at);
        along([...line, line[0]]);
        const [ys, xs] = [line.map((p) => p[1]), line.map((p) => p[0])];
        const [t, b] = [Math.min(...ys), Math.max(...ys)];
        return () => {
          sheet.field([Math.min(...xs), t, Math.max(...xs), b], (x, y) => (inside(x, y, line) ? 0.2 + (0.34 * (y - t)) / (b - t || 1) : 0), tone(s));
          s.through.forEach((n, i) => {
            const m = s.through[(i + 1) % s.through.length];
            if (!sides.has([n, m].sort().join('\n'))) sheet.row([at(n), at(m)], { size: 0.72, tone: tone(s) });
          });
        };
      }
      case 'circle': {
        const [[cx, cy], r] = [at(s.center), s.radius * fit.scale];
        const ring = Array.from({ length: 49 }, (_, i): XY => [cx + r * Math.cos((i * Math.PI) / 24), cy + r * Math.sin((i * Math.PI) / 24)]);
        along(ring);
        if (s.label) say([[cx, cy - r - 18 * k], [cx, cy + r + 18 * k]], s.label, RANK.side, SIZE.label);
        return () => {
          sheet.field([cx - r, cy - r, cx + r, cy + r], (x, y) => (r - Math.hypot(x - cx, y - cy) < 7 ? 0 : 0.22));
          const many = Math.max(8, Math.round((2 * Math.PI * r) / 8));
          for (let i = 0; i < many; i++) sheet.dot(cx + r * Math.cos((2 * Math.PI * i) / many), cy + r * Math.sin((2 * Math.PI * i) / many), 0.8);
        };
      }
      case 'curve': {
        const line = s.through.map(fit.toStage);
        const last = line[line.length - 1];
        along(line);
        if (s.label) say([[last[0] + 8 * k, last[1] - 20 * k], ...around(last, 28 * k)], s.label, RANK.side, SIZE.label);
        return () => sheet.row(line.length < 40 ? smooth(line) : line, { size: 0.86, tone: (s.highlight ?? true) ? 'sea' : 'ink', every: 7 });
      }
      case 'segment': {
        const [a, b] = [at(s.from), at(s.to)];
        along([a, b]);
        if (s.label) {
          const half = width(s.label, SIZE.label * k, 620) / 2;
          const mid: XY = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
          const other: XY = [2 * mid[0] - middle[0], 2 * mid[1] - middle[1]];
          // The side away from the figure first, further out, then inside.
          say([middle, other].flatMap((from) => [18, 32].map((g) => labelSpot(a, b, from, g * k, half))), s.label, RANK.side, SIZE.label);
        }
        return () => sheet.row([a, b], { size: s.highlight ? 0.94 : 0.8, tone: tone(s), arrow: s.arrow === true });
      }
      case 'bond': {
        const [a, b] = [at(s.from), at(s.to)];
        along([a, b]);
        const l = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
        const [ux, uy] = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
        const [from, to] = [s.from, s.to].map((n) => (10 + 7 * (written.get(n)?.length ?? 1)) * k);
        const beside = s.order >= 3 ? [-9, 0, 9] : s.order === 2 ? [-5, 5] : [0];
        return () => {
          for (const o of beside) {
            const [nx, ny] = [-uy * o, ux * o];
            sheet.row([[a[0] + ux * from + nx, a[1] + uy * from + ny], [b[0] - ux * to + nx, b[1] - uy * to + ny]], { size: 0.62, every: 7 });
          }
        };
      }
      case 'angle': {
        const [o, f, t] = [at(s.at), at(s.from), at(s.to)];
        if (s.right) return () => sheet.row(rightAngleMark(o, f, t, 26), { size: 0.46, every: 7 });
        if (s.label) say([40, 56, 72].map((r) => angleArc(o, f, t, r * Math.max(1, k * 0.8)).label), s.label, RANK.side, SIZE.angle);
        const [from, to] = [f, t].map((p) => Math.atan2(p[1] - o[1], p[0] - o[0]));
        const turn = Math.atan2(Math.sin(to - from), Math.cos(to - from));
        return () => sheet.row(Array.from({ length: 25 }, (_, i): At => [o[0] + 38 * Math.cos(from + (turn * i) / 24), o[1] + 38 * Math.sin(from + (turn * i) / 24)]), { size: 0.46, every: 7 });
      }
      case 'label': {
        const spot = typeof s.at === 'string' ? at(s.at) : fit.toStage(s.at);
        if (repeats(s.text)) return () => undefined;
        // A molecule's atoms stay where they are; anything else may step aside.
        if (spec.bare) say([spot], s.text, RANK.fixed, 22, { chem: true });
        else say([spot, ...around(spot, 16 * k)], s.text, RANK.label, SIZE.label);
        return () => undefined;
      }
    }
  };

  const shapes = [...spec.shapes].sort((a, b) => ORDER[a.kind] - ORDER[b.kind]);
  const parts = shapes.map(plan);
  const dots = spec.bare ? [] : Object.entries(spec.points).map(([name, p]) => ({ name, xy: fit.toStage(p) }));
  for (const { name, xy } of dots) {
    if (labelled(name)) continue;
    const [dx, dy] = [xy[0] - middle[0], xy[1] - middle[1]];
    const l = Math.hypot(dx, dy) || 1;
    const spots: XY[] = [[xy[0] + (dx / l) * 20 * k, xy[1] + (dy / l) * 20 * k], ...around(xy, 20 * k)];
    words.push({ group: shapes.length, spots, text: name, size: SIZE.name * k, tone: 'soft', rank: RANK.name });
  }
  const axes = spec.axes ? drawAxes(sheet, fit, words, along, k) : undefined;
  const placed = placeWords(words, strokes, dots.map(({ xy: [x, y] }) => ({ x0: x - 6, y0: y - 6, x1: x + 6, y1: y + 6 })));
  const write = (group: number) => placed.filter((w) => w.group === group).forEach((w) => sheet.text(w.at[0], w.at[1], w.text, { size: w.size, weight: 620, tone: w.tone, chem: w.chem }));

  if (axes !== undefined) sheet.part(() => { axes(); write(AXES); });
  parts.forEach((print, i) => sheet.part(() => { print(); write(i); }));
  if (dots.length > 0) sheet.part(() => { for (const { xy } of dots) sheet.dot(xy[0], xy[1], 1.5); write(shapes.length); });
  if (spec.formula.length > 0) {
    // Read from across the room, but never larger than the figure it explains.
    const size = SIZE.formula * Math.min(k, 1.25);
    // Under the lowest word: large letters push some below the figure.
    const low = Math.max(H + 16, ...placed.map((w) => w.at[1] + w.size * 0.6));
    sheet.part(() => spec.formula.forEach((line, i) => {
      const last = i === spec.formula.length - 1;
      sheet.text(W / 2, low + 18 + i * size * 1.45, line, { size: last ? size : size * 0.8, weight: 640, tone: last ? 'ink' : 'soft', chem: spec.bare });
    }));
  }
  return sheet;
}

/** Through sampled points, soft between them: 15 samples drawn straight read as corners. */
function smooth(p: readonly XY[]): At[] {
  const out: At[] = [p[0]];
  for (let i = 0; i < p.length - 1; i++) {
    const [a, b, c, e] = [p[i - 1] ?? p[i], p[i], p[i + 1], p[i + 2] ?? p[i + 1]];
    for (let j = 1; j <= 8; j++) {
      const t = j / 8;
      const of = (n: 0 | 1) => 0.5 * (2 * b[n] + (c[n] - a[n]) * t + (2 * a[n] - 5 * b[n] + 4 * c[n] - e[n]) * t * t + (3 * b[n] - a[n] - 3 * c[n] + e[n]) * t ** 3);
      out.push([of(0), of(1)]);
    }
  }
  return out;
}

/** x and y through the origin, with round numbers that step aside for labels. */
function drawAxes(sheet: Sheet, fit: ReturnType<typeof fitFigure>, words: Word[], along: (path: readonly XY[]) => void, k: number): () => void {
  const { minX, maxX, minY, maxY } = fit.bounds;
  const [ox, oy] = fit.toStage([0, 0]);
  const x: At[] = [[Math.min(ox, fit.toStage([minX, 0])[0]) - 14, oy], [fit.toStage([maxX, 0])[0] + 34, oy]];
  const y: At[] = [[ox, Math.max(oy, fit.toStage([0, minY])[1]) + 14], [ox, fit.toStage([0, maxY])[1] - 34]];
  along(x);
  along(y);
  const step = niceStep(Math.max(maxX - minX, maxY - minY));
  const ticks: At[] = [];
  const tick = (v: number, spot: At, text: XY) => {
    if (Math.abs(v) < step / 2) return;
    ticks.push(spot);
    words.push({ group: AXES, spots: [text], text: number(v), size: SIZE.tick * k, tone: 'soft', rank: RANK.tick, optional: true });
  };
  for (let v = Math.ceil(minX / step) * step; v <= maxX + 1e-9; v += step) { const [px] = fit.toStage([v, 0]); tick(v, [px, oy], [px, oy + 20 * k]); }
  for (let v = Math.ceil(minY / step) * step; v <= maxY + 1e-9; v += step) { const [, py] = fit.toStage([0, v]); tick(v, [ox, py], [ox - 22 * k, py]); }
  return () => {
    for (const line of [x, y]) sheet.row(line, { size: 0.26, tone: 'soft', arrow: true });
    for (const [px, py] of ticks) sheet.dot(px, py, 0.62, 'soft');
  };
}
