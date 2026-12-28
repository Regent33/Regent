// From school: a molecule, bodies on their orbits, and a double helix.
import type { Tone } from '../print/press';
import { type Dot, line, type Part, scene, type Scene, type V, type Word } from './scene';
import { skin } from './skin';
import { solid } from './solid';

const TAU = 2 * Math.PI;

const ATOMS: Record<string, [number, Tone]> = {
  H: [0.3, 'soft'],
  C: [0.46, 'ink'],
  N: [0.45, 'sea'],
  O: [0.44, 'sea'],
  S: [0.55, 'sea'],
  P: [0.55, 'ink'],
  CL: [0.54, 'soft'],
  F: [0.4, 'soft'],
  NA: [0.56, 'soft'],
};

/** Atoms and what holds them together. */
export function molecule({
  atoms,
  bonds,
}: {
  atoms: readonly { el: string; at: V }[];
  bonds: readonly (readonly [number, number, number?])[];
}): Scene {
  const far = Math.max(...atoms.map((a) => Math.hypot(...a.at)), 0.6);
  const k = 0.8 / far;
  const ball = Math.min(1, 1.05 * k);
  const parts = atoms.map((a): Part => {
    const [r, tone] = ATOMS[a.el.toUpperCase()] ?? [0.5, 'ink'];
    const s = 2 * r * ball * 0.86;
    return { shape: 'ball', at: [a.at[0] * k, a.at[1] * k, a.at[2] * k], size: [s, s, s], tone };
  });
  const dots = parts.flatMap((p, i) => skin(p, 0.038, i));
  for (const [a, b, order = 1] of bonds)
    for (let o = 0; o < order; o++) {
      const off = (o - (order - 1) / 2) * 0.09;
      const [p, q] = [parts[a].at!, parts[b].at!];
      dots.push(...line([p[0], p[1] + off, p[2]], [q[0], q[1] + off, q[2]], 0.048, 1.45, 'ink'));
    }
  return scene({
    dots,
    solids: parts.map((p, i) => ({ part: i, hit: solid(p) })),
    words: atoms.map((a, i) => ({ at: parts[i].at!, text: a.el, weight: 700, size: 19 })),
    pitch: 0.24,
  });
}

/** Bodies on their ways around another, each at its own pace. */
export function orbits({ center, bodies }: { center: string; bodies: readonly { name: string; days?: number; size?: number }[] }): Scene {
  const R = (i: number) => 0.34 + ((i + 1) / bodies.length) * 0.78;
  const still: Dot[] = skin({ shape: 'ball', size: [0.36, 0.36, 0.36], tone: 'sea' }, 0.034, 0);
  bodies.forEach((_, i) => {
    const many = Math.round((TAU * R(i)) / 0.042);
    for (let k = 0; k < many; k++)
      still.push({ at: [R(i) * Math.cos((TAU * k) / many), 0, R(i) * Math.sin((TAU * k) / many)], s: 0.62, tone: 'soft' });
  });
  const most = Math.max(...bodies.map((b) => b.size ?? 1));
  const move = (t: number) => {
    const dots = [...still];
    const words: Word[] = [{ at: [0, 0.27, 0], text: center, weight: 660 }];
    bodies.forEach((b, i) => {
      const a = i * 2.2 + (t * 0.55) / Math.sqrt((b.days ?? 100 * (i + 1)) / (bodies[0].days ?? 100));
      const at: V = [R(i) * Math.cos(a), 0, R(i) * Math.sin(a)];
      const s = 0.07 + 0.13 * Math.cbrt((b.size ?? 1) / most);
      dots.push(...skin({ shape: 'ball', size: [s, s, s], at, tone: 'ink' }, 0.026, i + 1));
      words.push({ at: [at[0], s / 2 + 0.07, at[2]], text: b.name, size: 15 });
    });
    return { dots, words };
  };
  return scene({ ...move(0), move, solids: [{ part: 0, hit: solid({ shape: 'ball', size: [0.35, 0.35, 0.35] }) }], pitch: 0.46 });
}

/** Two strands around each other, held by pairs. */
export function helix({ pairs, turns = 2 }: { pairs: readonly string[]; turns?: number }): Scene {
  const dots: Dot[] = [];
  const at = (k: number, side: number): V => {
    const a = k * turns * TAU + side * Math.PI;
    return [0.36 * Math.cos(a), (0.5 - k) * 2, 0.36 * Math.sin(a)];
  };
  for (let i = 0; i <= 96; i++)
    for (const side of [0, 1]) {
      const p = at(i / 96, side);
      dots.push({ at: p, s: 1.62, tone: side === 0 ? 'ink' : 'sea' });
    }
  const words: Word[] = [];
  pairs.forEach((p, i) => {
    const k = (i + 0.5) / pairs.length;
    const [a, b] = [at(k, 0), at(k, 1)];
    dots.push(...line(a, [0, a[1], 0], 0.036, 1.25, 'ink'), ...line([0, b[1], 0], b, 0.036, 1.25, 'sea'));
    const n: V = [-a[2] / 0.36, 0, a[0] / 0.36];
    words.push(
      { at: [a[0] * 0.5, a[1], a[2] * 0.5], n, both: true, text: p[0] ?? '', size: 15, weight: 680 },
      { at: [b[0] * 0.5, b[1], b[2] * 0.5], n, both: true, text: p[1] ?? '', size: 15, weight: 680 },
    );
  });
  return scene({ dots, words, pitch: 0.12, yaw: 0.3 });
}
