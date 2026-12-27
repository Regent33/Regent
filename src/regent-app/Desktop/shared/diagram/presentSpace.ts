// The diagram kinds in space: a globe, solids, models of a few parts,
// landscapes, columns, points, molecules, orbits and a double helix. The same
// lenient intake and strict caps as the flat ones. A formula is read by
// space/formula, never run.
import { arr, maybe, name, names, num, rec, table } from './presentNew';
import { formula } from './space/formula';
import type { Part, Shape, V } from './space/scene';

export type SpaceSpec =
  | { type: 'globe'; title: string; places: { name: string; lat: number; lon: number }[]; ways: [number, number][] }
  | { type: 'solid'; title: string; shape: Shape; size: V; names: { r?: string; w?: string; h?: string; d?: string }; formula: string[] }
  | { type: 'model'; title: string; parts: Part[] }
  | { type: 'surface'; title: string; z?: string; x: [number, number]; y: [number, number]; values?: number[][] }
  | { type: 'bars3d'; title: string; rows: string[]; columns: string[]; values: number[][]; unit?: string }
  | { type: 'scatter3d'; title: string; axes: [string, string, string]; points: { label?: string; x: number; y: number; z: number; mark?: boolean }[] }
  | { type: 'molecule3d'; title: string; atoms: { el: string; at: V }[]; bonds: [number, number, number][] }
  | { type: 'orbits'; title: string; center: string; bodies: { name: string; days?: number; size?: number }[] }
  | { type: 'helix'; title: string; pairs: string[]; turns: number };

type Raw = Record<string, unknown>;
const MOST = { places: 12, ways: 14, parts: 24, points: 16, atoms: 30, bonds: 40, bodies: 8, pairs: 16 } as const;
const SHAPES: Record<string, Shape> = {
  box: 'box', cube: 'box', cuboid: 'box', prism: 'box', ball: 'ball', sphere: 'ball', cylinder: 'cylinder', cone: 'cone',
  pyramid: 'pyramid', ring: 'ring', torus: 'ring',
};

const shapeOf = (v: unknown): Shape | undefined => (typeof v === 'string' ? SHAPES[v.toLowerCase().trim()] : undefined);
const spot = (v: unknown): V | undefined => {
  const o = rec(v);
  const [x, y, z] = (Array.isArray(v) ? v : [o.x, o.y, o.z]).map((n) => num(n, 1e6));
  return x === undefined || y === undefined || z === undefined ? undefined : [x, y, z];
};
/** Right, up and deep, all above zero; one number counts for all three. */
const sizeOf = (v: unknown, shape: Shape): V | undefined => {
  const one = num(v, 1e6);
  const all = one === undefined ? spot(v) : ([one, shape === 'ring' ? one / 4 : one, one] as const);
  return all === undefined || all.some((n) => n <= 0) ? undefined : all;
};
const range = (v: unknown): [number, number] => {
  const [a, b] = arr(v, 2).map((n) => num(n, 1e4));
  return a !== undefined && b !== undefined && b > a ? [a, b] : [-3, 3];
};

function solid(o: Raw, title: string): SpaceSpec | null {
  const shape = shapeOf(o.shape);
  if (shape === undefined) return null;
  const size = sizeOf(o.size, shape) ?? [2, 2, 2];
  const says = rec(o.names ?? o.labels);
  const lines = typeof o.formula === 'string' ? [o.formula] : names(o.formula, 3, 60);
  const word = (key: 'r' | 'w' | 'h' | 'd', other: string) => maybe(key, name(says[key] ?? says[other], 24));
  return { type: 'solid', title, shape, size, names: { ...word('r', 'radius'), ...word('w', 'width'), ...word('h', 'height'), ...word('d', 'depth') }, formula: lines };
}

function model(o: Raw, title: string): SpaceSpec | null {
  const parts = arr(o.parts, MOST.parts).flatMap((p): Part[] => {
    const r = rec(p);
    const shape = shapeOf(r.shape ?? r.kind);
    const size = shape && sizeOf(r.size, shape);
    if (shape === undefined || size === undefined) return [];
    return [{ shape, size, at: spot(r.at ?? r.position) ?? [0, 0, 0], ...maybe('label', name(r.label ?? r.name, 40)), ...(r.highlight === true ? { tone: 'sea' as const } : {}), ...(r.clear === true ? { clear: true } : {}) }];
  });
  return parts.length === 0 ? null : { type: 'model', title, parts };
}

function surface(o: Raw, title: string): SpaceSpec | null {
  const z = typeof o.z === 'string' ? o.z.replace(/^\s*z\s*=/, '').trim().slice(0, 120) : undefined;
  if (z !== undefined && formula(z) !== undefined) return { type: 'surface', title, z, x: range(o.x), y: range(o.y) };
  const rows = arr(o.values, 40).map((r) => arr(r, 40).map((v) => num(v) ?? 0));
  const long = Math.min(...rows.map((r) => r.length));
  return rows.length < 2 || long < 2 ? null : { type: 'surface', title, x: [0, 1], y: [0, 1], values: rows.map((r) => r.slice(0, long)) };
}

function globe(o: Raw, title: string): SpaceSpec | null {
  const places = arr(o.places ?? o.points, MOST.places).flatMap((p) => {
    const r = rec(p);
    const [n, lat, lon] = [name(p, 40), num(r.lat ?? r.latitude, 90), num(r.lon ?? r.lng ?? r.longitude, 180)];
    return n === undefined || lat === undefined || lon === undefined ? [] : [{ name: n, lat, lon }];
  });
  // A way joins two places, by their number in the list or by name.
  const find = (v: unknown) => (typeof v === 'number' ? v : places.findIndex((p) => p.name === v));
  const ways = arr(o.ways ?? o.routes, MOST.ways).flatMap((w): [number, number][] => {
    const [a, b] = (Array.isArray(w) ? w : [rec(w).from, rec(w).to]).map(find);
    return places[a] === undefined || places[b] === undefined || a === b ? [] : [[a, b]];
  });
  return places.length === 0 ? null : { type: 'globe', title, places, ways };
}

function molecule(o: Raw, title: string): SpaceSpec | null {
  const ids = new Map<unknown, number>();
  const atoms: { el: string; at: V }[] = [];
  arr(o.atoms, MOST.atoms).forEach((a, i) => {
    const r = rec(a);
    const [el, at] = [name(r.el ?? r.element ?? r.symbol, 2), spot(r.at ?? a)];
    if (el === undefined || at === undefined) return;
    ids.set(i, atoms.length);
    if (r.id !== undefined) ids.set(r.id, atoms.length);
    atoms.push({ el, at });
  });
  const bonds = arr(o.bonds, MOST.bonds).flatMap((b): [number, number, number][] => {
    const r = rec(b);
    const [from, to, order] = Array.isArray(b) ? b : [r.from, r.to, r.order];
    const [x, y] = [ids.get(from), ids.get(to)];
    return x === undefined || y === undefined || x === y ? [] : [[x, y, Math.min(3, Math.max(1, Math.round(num(order) ?? 1)))]];
  });
  return atoms.length < 2 || bonds.length === 0 ? null : { type: 'molecule3d', title, atoms, bonds };
}

/** One of the kinds in space, by its normalized name; `null` for any other. */
export function validateSpace(type: string, o: Raw, title: string): SpaceSpec | null {
  switch (type) {
    case 'globe':
    case 'earth':
      return globe(o, title);
    case 'solid':
    case 'body':
      return solid(o, title);
    case 'model':
    case 'model3d':
    case '3dmodel':
      return model(o, title);
    case 'surface':
    case 'landscape':
      return surface(o, title);
    case 'bars3d':
    case '3dbars':
    case 'bar3d': {
      const all = table(o, 8, 10);
      return all === undefined ? null : { type: 'bars3d', title, ...all, ...maybe('unit', name(o.unit, 24)) };
    }
    case 'scatter3d':
    case '3dscatter': {
      const points = arr(o.points, MOST.points).flatMap((p) => {
        const at = spot(p);
        return at === undefined ? [] : [{ x: at[0], y: at[1], z: at[2], ...maybe('label', name(p, 40)), ...(rec(p).mark === true || rec(p).highlight === true ? { mark: true } : {}) }];
      });
      const [x, y, z] = names(o.axes, 3, 24);
      return points.length === 0 ? null : { type: 'scatter3d', title, axes: [x ?? 'x', y ?? 'y', z ?? 'z'], points };
    }
    case 'molecule3d':
    case '3dmolecule':
      return molecule(o, title);
    case 'orbits':
    case 'orbit':
    case 'solarsystem': {
      const bodies = arr(o.bodies ?? o.planets, MOST.bodies).flatMap((b) => {
        const [n, days, size] = [name(b, 30), num(rec(b).days ?? rec(b).period), num(rec(b).size)];
        return n === undefined ? [] : [{ name: n, ...maybe('days', days && days > 0 ? days : undefined), ...maybe('size', size && size > 0 ? size : undefined) }];
      });
      return bodies.length === 0 ? null : { type: 'orbits', title, center: name(o.center, 30) ?? 'Sun', bodies };
    }
    case 'helix':
    case 'dna': {
      const pairs = arr(o.pairs, MOST.pairs).flatMap((p) => (typeof p === 'string' && /^[A-Za-z]{2}$/.test(p.replace(/[-:\s]/g, '')) ? [p.replace(/[-:\s]/g, '').toUpperCase()] : []));
      return { type: 'helix', title, pairs: pairs.length > 0 ? pairs : ['AT', 'CG', 'GC', 'TA', 'AT', 'GC', 'CG', 'TA'], turns: Math.min(4, Math.max(1, num(o.turns) ?? 2)) };
    }
    default:
      return null;
  }
}
