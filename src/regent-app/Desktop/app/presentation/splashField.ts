// The dots behind the startup screen, as something alive: they breathe, stir
// where Regent looks, and give way where his glasses land. This file says where
// one dot is and how big; SplashDots draws them all.

export interface Ring {
  /** When it began, in seconds. */
  readonly at: number;
  /** 1 is the first landing. */
  readonly force: number;
}

export interface Scene {
  /** Seconds since the start. */
  readonly time: number;
  /** Where his glasses stand. */
  readonly x: number;
  readonly y: number;
  /** -1 he looks left, 1 right, 0 straight ahead. */
  readonly gaze: number;
  readonly rings: readonly Ring[];
  /** The pointer, and how much it counts, 0 to 1. */
  readonly pointer?: readonly [number, number];
  readonly near: number;
}

export const RING_S = 1.5;
const RESTING = 1;
/** No dot gets bigger than this, or two would touch. */
export const BIGGEST = 4;

const soft = (from: number, to: number, x: number) => {
  const k = Math.min(1, Math.max(0, (x - from) / (to - from)));
  return k * k * (3 - 2 * k);
};

/** Where the dot that belongs at x, y is now, and its radius. */
export function dot(x: number, y: number, s: Scene): readonly [x: number, y: number, radius: number] {
  const t = s.time;
  const [dx, dy] = [x - s.x, y - s.y];
  const far = Math.hypot(dx, dy) || 1;
  // They make room for him, softly.
  const room = soft(0.42, 1, Math.hypot(dx / 300, dy / 200));
  if (room === 0) return [x, y, 0];
  // Breathing: two slow swells that cross, so it never repeats to the eye.
  const breath = Math.sin(x * 0.0062 + y * 0.0044 - t * 1.25) * 0.6 + Math.sin(y * 0.0071 - x * 0.0031 + t * 0.85) * 0.4;
  let radius = RESTING * (1 + 0.55 * breath) + 0.9 * Math.max(0, breath) ** 2;
  let [px, py] = [x + 2.4 * Math.sin(y * 0.012 + t * 0.9), y + 2.4 * Math.cos(x * 0.011 + t * 0.75)];
  // Where he looks they stir: small waves that run away from his eyes.
  const toward = Math.max(0, (dx / far) * s.gaze);
  if (toward > 0) radius += 3.1 * toward ** 2 * (0.5 + 0.5 * Math.sin(far / 38 - t * 9)) * Math.exp(-far / 760);
  // A landing pushes them outward, and they swing back.
  for (const { at, force } of s.rings) {
    const age = t - at;
    if (age < 0 || age > RING_S) continue;
    const edge = (far - 130 - 1150 * (1 - Math.exp(-1.7 * age))) / 78;
    const wave = force * Math.exp(-edge * edge) * (1 - age / RING_S);
    radius += 2.7 * wave;
    px += (dx / far) * 18 * wave;
    py += (dy / far) * 18 * wave;
  }
  if (s.pointer !== undefined) radius += 1.5 * s.near * Math.exp(-((x - s.pointer[0]) ** 2 + (y - s.pointer[1]) ** 2) / 9800);
  return [px, py, Math.min(BIGGEST, radius) * room];
}
