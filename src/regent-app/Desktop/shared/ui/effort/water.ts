// The splash where the effort slider's water hits the thumb: the foam that
// boils around it, how many drops leave, which way, and how they fall. Pixels
// and seconds. Pure; EffortWater draws it.

interface Point {
  readonly x: number;
  readonly y: number;
}

export interface Puff extends Point {
  readonly r: number;
}

export interface Drop extends Point {
  readonly vx: number;
  readonly vy: number;
  readonly r: number;
  /** Seconds left, and how many it started with. */
  readonly life: number;
  readonly from: number;
}

const GRAVITY = 520;
const MOST = 48;
const PUFFS = 22;
const DEGREES = Math.PI / 180;

/** The foam around `middle` (the thumb's round end) at time `t`. Every puff
 * is thrown out, swells, shrinks and starts again, each in its own time. */
export function foam(middle: Point, power: number, t: number): readonly Puff[] {
  return Array.from({ length: PUFFS }, (_, i) => {
    const age = (t * (1.1 + 0.09 * (i % 5)) + i * 0.618) % 1;
    // From over the top, round the side the water hits, to underneath.
    const angle = (52 + ((i * 97) % 200)) * DEGREES;
    const out = 9 + (4 + 13 * power) * (1 - (1 - age) ** 2);
    return {
      x: middle.x + Math.cos(angle) * out,
      y: middle.y - Math.sin(angle) * out,
      r: (1.2 + 6.3 * power) * Math.sin(Math.PI * age) * (0.75 + 0.25 * Math.cos(i * 2)),
    };
  });
}

/** Water off a round thing: half of it over the top and on to the right, the
 * rest back and up, a little underneath. */
function spray(hit: Point, power: number, random: () => number): Drop {
  const way = random();
  const [least, spread, carry] = way < 0.5 ? [45, 35, 1.7] : way < 0.88 ? [100, 55, 1] : [200, 45, 1];
  const angle = (least + random() * spread) * DEGREES;
  const speed = (55 + 125 * power) * (0.6 + 0.4 * random());
  const life = 0.32 + 0.3 * random();
  // Off the top of the thumb or the bottom of it, not out of its middle.
  const side = Math.sin(angle) > 0 ? -1 : 1;
  return {
    x: hit.x + random() * 4,
    y: hit.y + side * (3 + 6 * random()),
    vx: Math.cos(angle) * speed * carry,
    vy: -Math.sin(angle) * speed,
    r: 0.9 + (0.7 + 1.5 * power) * random(),
    life,
    from: life,
  };
}

/** The drops `dt` later. `power` is the jet's, 0 to 1; `push` is how fast the
 * thumb is moving away along it, which throws up more. */
export function splash(
  drops: readonly Drop[],
  hit: Point,
  power: number,
  push: number,
  dt: number,
  random: () => number = Math.random,
): readonly Drop[] {
  const left = drops
    .filter((d) => d.life > dt)
    .map((d) => ({ ...d, x: d.x + d.vx * dt, y: d.y + d.vy * dt, vy: d.vy + GRAVITY * dt, life: d.life - dt }));
  if (power <= 0) return left;
  const rate = 8 * power + 30 * power * power + Math.max(0, push) * 0.08;
  const count = Math.min(MOST - left.length, Math.floor(rate * dt + random()));
  return [...left, ...Array.from({ length: Math.max(0, count) }, () => spray(hit, power, random))];
}
