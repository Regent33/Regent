// A scene: dots and words in space. x runs right, y up, z toward you, and all
// of it lies within about 1 of the middle. Turning and drawing it is view.ts.
import type { Tone } from '../print/press';

export type V = readonly [number, number, number];

export interface Dot {
  at: V;
  /** Which way its surface looks; none: the same from all sides. */
  n?: V;
  s: number;
  tone: Tone;
  part?: number;
  /** Seen from behind too. */
  back?: boolean;
  /** As large in the light as in the shade. */
  even?: boolean;
}
export interface Word {
  at: V;
  text: string;
  size?: number;
  weight?: number;
  tone?: Tone;
  /** Seen only from its own side; with `both`, from either, and not edge-on. */
  n?: V;
  both?: boolean;
  /** Written beside the whole thing, with a row of dots to its place; `half` is how far the thing reaches there. */
  side?: 1 | -1;
  half?: number;
}
/** Whether something stands on the way from `o` along `d`. */
export type Hit = (o: V, d: V) => boolean;
export interface Scene {
  dots: Dot[];
  words: Word[];
  solids: { part: number; hit: Hit }[];
  yaw: number;
  pitch: number;
  zoom?: number;
  /** How far it reaches from its axis, whichever way it is turned. */
  reach?: number;
  /** Moves dots and words with time. */
  move?: (seconds: number) => { dots: Dot[]; words: Word[] };
}

export type Shape = 'box' | 'ball' | 'cylinder' | 'cone' | 'pyramid' | 'ring';

export interface Part {
  shape: Shape;
  at?: V;
  size: V;
  label?: string;
  tone?: Tone;
  clear?: boolean;
}

/** Dots along a line in space. */
export const line = (a: V, b: V, gap: number, s: number, tone: Tone): Dot[] => {
  const many = Math.max(1, Math.round(Math.hypot(b[0] - a[0], b[1] - a[1], b[2] - a[2]) / gap));
  return Array.from({ length: many + 1 }, (_, i) => ({
    at: [a[0] + ((b[0] - a[0]) * i) / many, a[1] + ((b[1] - a[1]) * i) / many, a[2] + ((b[2] - a[2]) * i) / many] as V,
    s,
    tone,
  }));
};

export const scene = (over: Partial<Scene>): Scene => ({ dots: [], words: [], solids: [], yaw: 0.6, pitch: 0.42, ...over });
