// Butler's math figures: named points in math units (y up) and the shapes
// drawn through them. The model writes the spec; this is its trust gate
// (lenient intake, strict caps: a broken shape is dropped, nothing drawable
// is no figure) and the one place math units become stage pixels.
export type FigurePt = readonly [number, number];

export type FigureShape =
  | { kind: 'segment'; from: string; to: string; label?: string; highlight?: boolean; arrow?: boolean }
  | { kind: 'polygon'; through: string[]; highlight?: boolean }
  | { kind: 'circle'; center: string; radius: number; label?: string }
  | { kind: 'angle'; at: string; from: string; to: string; label?: string; right?: boolean }
  | { kind: 'curve'; through: FigurePt[]; label?: string; highlight?: boolean }
  // `at` is a point's name or a spot in math units: models write both.
  | { kind: 'label'; at: string | FigurePt; text: string }
  // A chemical bond: one, two or three parallel lines (see molecule).
  | { kind: 'bond'; from: string; to: string; order: number };

export type FigureSpec = {
  type: 'figure';
  title: string;
  points: Record<string, FigurePt>;
  shapes: FigureShape[];
  axes: boolean;
  formula: string[];
  /** No point dots or names: a molecule writes its atoms as labels. */
  bare?: boolean;
};

const CAP = { points: 16, shapes: 24, curve: 64, label: 40, formula: 3, line: 60, coord: 10_000 } as const;

const str = (v: unknown, max: number): string | undefined =>
  typeof v === 'string' && v.trim() !== '' ? v.trim().slice(0, max) : undefined;

const num = (v: unknown): number | undefined =>
  typeof v === 'number' && Number.isFinite(v) && Math.abs(v) <= CAP.coord ? v : undefined;

function pt(v: unknown): FigurePt | undefined {
  const o = (v ?? {}) as Record<string, unknown>;
  const [x, y] = Array.isArray(v) ? [num(v[0]), num(v[1])] : [num(o.x), num(o.y)];
  return x === undefined || y === undefined ? undefined : [x, y];
}

// `{"A":[0,0]}`, `{"A":{"x":0,"y":0}}` or `[{"name":"A","x":0,"y":0}]`. A
// null-prototype map: a point named "__proto__" is just a name.
function points(v: unknown): Record<string, FigurePt> | null {
  const entries: [unknown, unknown][] = Array.isArray(v)
    ? v.map((p) => {
        const o = (p ?? {}) as Record<string, unknown>;
        return [o.name ?? o.id ?? o.label, p];
      })
    : v && typeof v === 'object'
      ? Object.entries(v)
      : [];
  if (entries.length > CAP.points) return null;
  const out: Record<string, FigurePt> = Object.create(null);
  for (const [name, p] of entries) {
    const key = str(name, CAP.label);
    const at = pt(p);
    if (key && at) out[key] = at;
  }
  return out;
}

const flag = (on: unknown, key: 'highlight' | 'arrow' | 'right') => (on === true ? { [key]: true } : {});

function shape(v: unknown, has: (n: unknown) => n is string): FigureShape | null {
  if (!v || typeof v !== 'object') return null;
  const o = v as Record<string, unknown>;
  const label = str(o.label, CAP.label);
  const named = label ? { label } : {};
  const list = (Array.isArray(o.through ?? o.points) ? (o.through ?? o.points) : []) as unknown[];
  const { from, to, at, center } = o;
  switch (o.kind ?? o.type) {
    case 'segment':
    case 'line':
      return has(from) && has(to)
        ? { kind: 'segment', from, to, ...named, ...flag(o.highlight, 'highlight'), ...flag(o.arrow, 'arrow') }
        : null;
    case 'polygon':
    case 'triangle':
      return list.length >= 3 && list.length <= CAP.points && list.every(has)
        ? { kind: 'polygon', through: list, ...flag(o.highlight, 'highlight') }
        : null;
    case 'circle': {
      const radius = num(o.radius ?? o.r);
      return has(center) && radius !== undefined && radius > 0
        ? { kind: 'circle', center, radius, ...named }
        : null;
    }
    case 'angle':
      return has(at) && has(from) && has(to) ? { kind: 'angle', at, from, to, ...named, ...flag(o.right, 'right') } : null;
    case 'curve':
    case 'plot': {
      // Sampled points only: an expression is never evaluated.
      const through = list.slice(0, CAP.curve).map(pt).filter((p): p is FigurePt => p !== undefined);
      return through.length >= 2 ? { kind: 'curve', through, ...named, ...flag(o.highlight, 'highlight') } : null;
    }
    case 'bond': {
      const order = Math.min(3, Math.max(1, Math.round(num(o.order) ?? 1)));
      return has(from) && has(to) ? { kind: 'bond', from, to, order } : null;
    }
    case 'label': {
      const text = str(o.text ?? o.label, CAP.label);
      const spot = has(at) ? at : pt(at);
      return spot !== undefined && text ? { kind: 'label', at: spot, text } : null;
    }
    default:
      return null;
  }
}

export function validateFigure(raw: unknown, title: string): FigureSpec | null {
  if (!raw || typeof raw !== 'object') return null;
  const o = raw as Record<string, unknown>;
  const pts = points(o.points);
  if (!pts) return null;
  const has = (n: unknown): n is string => typeof n === 'string' && n in pts;
  const shapes = (Array.isArray(o.shapes) ? o.shapes : [])
    .slice(0, CAP.shapes)
    .map((s) => shape(s, has))
    .filter((s): s is FigureShape => s !== null);
  if (shapes.length === 0) return null;
  const lines = typeof o.formula === 'string' ? [o.formula] : Array.isArray(o.formula) ? o.formula : [];
  const formula = lines
    .map((l) => str(l, CAP.line))
    .filter((l): l is string => l !== undefined)
    .slice(0, CAP.formula);
  return { type: 'figure', title, points: pts, shapes, axes: o.axes === true, formula };
}

/** Math units → stage pixels: every point, curve and circle inside the
 * margin, one scale for both axes (no stretching), y flipped so up is up. */
export function fitFigure(
  figure: FigureSpec,
  stage: { width: number; height: number },
  margin: number,
): {
  scale: number;
  bounds: { minX: number; maxX: number; minY: number; maxY: number };
  toStage: (p: FigurePt) => [number, number];
} {
  const xs: number[] = [];
  const ys: number[] = [];
  const add = ([x, y]: FigurePt) => {
    xs.push(x);
    ys.push(y);
  };
  for (const p of Object.values(figure.points)) add(p);
  for (const s of figure.shapes) {
    if (s.kind === 'curve') s.through.forEach(add);
    if (s.kind === 'label' && typeof s.at !== 'string') add(s.at);
    if (s.kind === 'circle') {
      const [cx, cy] = figure.points[s.center];
      add([cx - s.radius, cy - s.radius]);
      add([cx + s.radius, cy + s.radius]);
    }
  }
  if (figure.axes) add([0, 0]);
  const [minX, maxX, minY, maxY] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
  const scale = Math.min(
    (stage.width - 2 * margin) / Math.max(maxX - minX, 1e-9),
    (stage.height - 2 * margin) / Math.max(maxY - minY, 1e-9),
  );
  const [midX, midY] = [(minX + maxX) / 2, (minY + maxY) / 2];
  return {
    scale,
    bounds: { minX, maxX, minY, maxY },
    toStage:([x, y]) => [stage.width / 2 + (x - midX) * scale, stage.height / 2 - (y - midY) * scale],
  };
}
