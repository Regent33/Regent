// More in space: crystals, a ball cut open, arrows in three directions, and a
// net of things tied together.
import type { MoreOf } from '../kinds';
import { type Dot, line, scene, type Part, type Scene, type V, type Word } from './scene';
import { skin } from './skin';
import { solid } from './solid';

const NEAR: Record<string, readonly V[]> = {
  // Where the atoms of one cell stand, in halves (quarters for diamond) of its edge.
  cubic: [], salt: [], body: [[0.5, 0.5, 0.5]], face: [[0.5, 0.5, 0], [0.5, 0, 0.5], [0, 0.5, 0.5]],
  diamond: [[0.5, 0.5, 0], [0.5, 0, 0.5], [0, 0.5, 0.5], [0.25, 0.25, 0.25], [0.75, 0.75, 0.25], [0.75, 0.25, 0.75], [0.25, 0.75, 0.75]],
};
export function lattice(s: MoreOf<'lattice'>): Scene {
  const cells = s.kind === 'diamond' ? 1 : 2;
  const atoms = new Map<string, V>();
  for (let x = 0; x <= cells; x++) for (let y = 0; y <= cells; y++) for (let z = 0; z <= cells; z++) for (const o of [[0, 0, 0] as V, ...NEAR[s.kind]]) {
    const v: V = [x + o[0], y + o[1], z + o[2]];
    if (v.every((c) => c <= cells + 1e-9)) atoms.set(v.join(), v);
    // The far sides of a cell belong to it too.
    for (const k of [0, 1, 2]) if (v[k] === 0) { const w = [...v] as [number, number, number]; w[k] = cells; if (w.every((c) => c <= cells)) atoms.set(w.join(), w); }
  }
  const all = [...atoms.values()];
  const reach = { cubic: 1, salt: 1, body: Math.sqrt(0.75), face: Math.SQRT1_2, diamond: Math.sqrt(3) / 4 }[s.kind];
  const k = 1.22 / cells;
  const at = (v: V): V => [(v[0] - cells / 2) * k, (v[1] - cells / 2) * k, (v[2] - cells / 2) * k];
  const odd = (v: V) => Math.round(v[0] + v[1] + v[2]) % 2 === 1;
  const parts = all.map((v): Part => {
    const other = s.kind === 'salt' ? odd(v) : !v.every(Number.isInteger);
    const r = s.kind === 'salt' ? (odd(v) ? 0.19 : 0.28) : 0.2;
    return { shape: 'ball', at: at(v), size: [r, r, r], tone: other ? 'sea' : 'ink' };
  });
  const dots: Dot[] = parts.flatMap((p, i) => skin(p, 0.05, i));
  all.forEach((a, i) => all.forEach((b, j) => {
    if (j > i && Math.abs(Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]) - reach) < 0.01) dots.push(...line(at(a), at(b), 0.055, 0.6, 'soft'));
  }));
  const words: Word[] = s.names.map((n, i) => ({ at: at(all.find((v) => (i === 0 ? !odd(v) : odd(v))) ?? all[0]), text: n, weight: 640, side: i === 0 ? -1 : 1, half: 0.1 }));
  return scene({ dots, words, solids: parts.map((p, i) => ({ part: i, hit: solid(p) })), pitch: 0.3, yaw: 0.5, reach: 0.95 });
}

/** Layers of a ball, with a quarter taken out so you can look inside. */
export function cutaway(s: MoreOf<'cutaway'>): Scene {
  const layers = [...s.layers].sort((a, b) => a.radius - b.radius);
  const R = layers[layers.length - 1].radius || 1;
  const size = 0.95;
  const edges = layers.map((l) => (l.radius / R) * size);
  const open = (x: number, z: number) => x > 0 && z > 0;
  const outer: Part = { shape: 'ball', size: [2 * size, 2 * size, 2 * size], tone: 'ink' };
  const dots: Dot[] = skin(outer, 0.05, 0).filter((d) => !open(d.at[0], d.at[2])).map((d) => ({ ...d, s: d.s * 0.92 }));
  const looks = [{ s: 1.3, tone: 'sea' }, { s: 0.95, tone: 'ink' }, { s: 0.75, tone: 'sea' }, { s: 0.55, tone: 'ink' }, { s: 1, tone: 'ink' }, { s: 0.5, tone: 'sea' }, { s: 0.8, tone: 'ink' }] as const;
  const step = 0.046;
  for (let y = -size; y <= size; y += step) for (let u = step / 2; u <= size; u += step) {
    const r = Math.hypot(u, y);
    const i = edges.findIndex((e) => r <= e);
    if (i < 0 || edges[i] - r < 0.012) continue;
    const { s: big, tone } = looks[i % looks.length];
    dots.push({ at: [u, y, 0], n: [0, 0, 1], s: big, tone, part: 1, even: true }, { at: [0, y, u], n: [1, 0, 0], s: big, tone, part: 1, even: true });
  }
  // What is left of the ball stands in the way of what lies behind it.
  const hit = (o: V, d: V): boolean => {
    const long = Math.hypot(...d);
    for (let t = 0.05; t < 2; t += 0.06) {
      const [x, y, z] = [o[0] + (d[0] / long) * t, o[1] + (d[1] / long) * t, o[2] + (d[2] / long) * t];
      if (Math.hypot(x, y, z) > size) return false;
      if (!open(x, z)) return true;
    }
    return false;
  };
  const words: Word[] = layers.map((l, i): Word => {
    const mid = ((edges[i - 1] ?? 0) + edges[i]) / 2;
    const up = 0.9 - (1.5 * i) / Math.max(1, layers.length - 1);
    return { at: [mid * Math.cos(up * 0.8), mid * Math.sin(up * 0.8), 0.01], text: l.label, weight: 640, side: i % 2 === 0 ? 1 : -1, half: 0 };
  });
  return scene({ dots, words, solids: [{ part: -9, hit }], pitch: 0.24, yaw: -Math.PI / 4, reach: 1 });
}

export function vectors3d(s: MoreOf<'vectors3d'>): Scene {
  const list = s.vectors.map((v, i) => ({ v: [v.x, v.z, v.y] as V, name: s.names[i] ?? '', tone: 'ink' as 'ink' | 'sea' }));
  if (s.sum && list.length > 1) list.push({ v: list.reduce<V>((a, b) => [a[0] + b.v[0], a[1] + b.v[1], a[2] + b.v[2]], [0, 0, 0]), name: 'Sum', tone: 'sea' });
  const k = 0.95 / Math.max(...list.map((l) => Math.hypot(...l.v)), 1e-9);
  const L = 1.02;
  const dots: Dot[] = [];
  for (const end of [[L, 0, 0], [0, L, 0], [0, 0, L]] as V[]) dots.push(...line([0, 0, 0], end, 0.06, 0.6, 'soft'));
  for (let i = 1; i <= 8; i++) for (let j = 1; j <= 8; j++) dots.push({ at: [(i * L) / 8, 0, (j * L) / 8], s: 0.34, tone: 'soft' });
  // As in school: x toward you, y to the right, z up.
  const words: Word[] = [{ at: [L + 0.08, 0, 0], text: 'x', tone: 'soft' }, { at: [0, L + 0.08, 0], text: 'z', tone: 'soft' }, { at: [0, 0, L + 0.08], text: 'y', tone: 'soft' }];
  for (const { v, name, tone } of list) {
    const tip: V = [v[0] * k, v[1] * k, v[2] * k];
    dots.push(...line([0, 0, 0], tip, 0.045, tone === 'sea' ? 1.5 : 1.2, tone), { at: tip, s: 2.4, tone });
    dots.push(...line(tip, [tip[0], 0, tip[2]], 0.07, 0.42, 'soft'));
    words.push({ at: [tip[0] * 1.08, tip[1] * 1.08 + 0.09, tip[2] * 1.08], text: name, weight: 660, size: 18 });
  }
  return scene({ dots, words, pitch: 0.36, yaw: -0.62 });
}

/** Things tied together pull at each other, the others push away, until all is quiet. */
export function network3d(s: MoreOf<'network3d'>): Scene {
  const n = s.nodes.length;
  const id = (name: string) => s.nodes.indexOf(name);
  const links = s.links.map((l) => [id(l.from), id(l.to)] as const).filter(([a, b]) => a >= 0 && b >= 0 && a !== b);
  const at = s.nodes.map((_, i): [number, number, number] => { const y = 1 - (2 * (i + 0.5)) / n; const r = Math.sqrt(1 - y * y); return [r * Math.cos(i * 2.39996), y, r * Math.sin(i * 2.39996)]; });
  for (let round = 0; round < 220; round++) {
    const cool = 0.09 * (1 - round / 220);
    const push = at.map((): [number, number, number] => [0, 0, 0]);
    const pull = (i: number, j: number, k: (far: number) => number) => {
      const d = [0, 1, 2].map((c) => at[j][c] - at[i][c]);
      const far = Math.hypot(d[0], d[1], d[2]) || 1e-6;
      for (const c of [0, 1, 2]) { push[i][c] += (d[c] / far) * k(far); push[j][c] -= (d[c] / far) * k(far); }
    };
    for (let i = 0; i < n; i++) for (let j = i + 1; j < n; j++) pull(i, j, (far) => -0.22 / (far * far));
    for (const [a, b] of links) pull(a, b, (far) => far * 1.1);
    at.forEach((p, i) => { const l = Math.hypot(...push[i]) || 1; for (const c of [0, 1, 2]) p[c] += (push[i][c] / l) * Math.min(l, 1) * cool - p[c] * 0.012; });
  }
  const mid = [0, 1, 2].map((c) => at.reduce((a, p) => a + p[c], 0) / n);
  const far = Math.max(...at.map((p) => Math.hypot(p[0] - mid[0], p[1] - mid[1], p[2] - mid[2])), 1e-6);
  const spot = at.map((p): V => [((p[0] - mid[0]) / far) * 0.92, ((p[1] - mid[1]) / far) * 0.92, ((p[2] - mid[2]) / far) * 0.92]);
  const ties = s.nodes.map((_, i) => links.filter(([a, b]) => a === i || b === i).length);
  const top = Math.max(...ties, 1);
  const parts = spot.map((p, i): Part => { const r = 0.12 + 0.16 * (ties[i] / top); return { shape: 'ball', at: p, size: [r, r, r], tone: ties[i] === top ? 'sea' : 'ink' }; });
  const dots: Dot[] = [...parts.flatMap((p, i) => skin(p, 0.038, i)), ...links.flatMap(([a, b]) => line(spot[a], spot[b], 0.05, 0.55, 'soft'))];
  return scene({ dots, words: s.nodes.map((name, i) => ({ at: [spot[i][0], spot[i][1] + parts[i].size[1] / 2 + 0.08, spot[i][2]], text: name, weight: ties[i] === top ? 680 : 580, size: 15 })), solids: parts.map((p, i) => ({ part: i, hit: solid(p) })), pitch: 0.2, yaw: 0.4 });
}
