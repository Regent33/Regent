// A molecule's structure on paper: atoms where the model places them, joined by
// single, double or triple bonds. A bare figure (no point dots or names), each
// atom's element written where it sits, so the figure drawing serves chemistry too.
import type { FigurePt, FigureShape, FigureSpec } from './figure';

const CAP = { atoms: 16, bonds: 24, element: 4, coord: 1000 } as const;

const num = (v: unknown) => (typeof v === 'number' && Number.isFinite(v) && Math.abs(v) <= CAP.coord ? v : undefined);
const str = (v: unknown, max: number) => (typeof v === 'string' && v.trim() !== '' ? v.trim().slice(0, max) : undefined);

export function validateMolecule(o: Record<string, unknown>, title: string): FigureSpec | null {
  const atoms = (Array.isArray(o.atoms) ? o.atoms : []).slice(0, CAP.atoms);
  const points: Record<string, FigurePt> = Object.create(null);
  const labels: FigureShape[] = [];
  atoms.forEach((a, i) => {
    const r = (a ?? {}) as Record<string, unknown>;
    const element = str(r.element ?? r.symbol ?? r.label, CAP.element);
    const [x, y] = [num(r.x), num(r.y)];
    if (!element || x === undefined || y === undefined) return;
    const id = str(r.id, 20) ?? `${element}${i + 1}`;
    points[id] = [x, y];
    labels.push({ kind: 'label', at: id, text: element });
  });
  const has = (n: unknown): n is string => typeof n === 'string' && n in points;
  const bonds: FigureShape[] = [];
  for (const b of (Array.isArray(o.bonds) ? o.bonds : []).slice(0, CAP.bonds)) {
    const r = (b ?? {}) as Record<string, unknown>;
    const order = Math.min(3, Math.max(1, Math.round(num(r.order) ?? 1)));
    if (has(r.from) && has(r.to) && r.from !== r.to) bonds.push({ kind: 'bond', from: r.from, to: r.to, order });
  }
  if (labels.length < 2 || bonds.length === 0) return null;
  const formula = str(o.formula, 40);
  return {
    type: 'figure',
    title,
    points,
    shapes: [...bonds, ...labels],
    axes: false,
    formula: formula ? [formula] : [],
    bare: true,
  };
}
