// The effort slider's water, from Medium to High: a small nozzle, a jet that
// widens as it goes, foam where it hits the thumb, and drops. Called by
// EffortWater every frame, with the line's middle at MID.
import { type Drop, foam } from './water';

/** Half the row: the middle of the line, and the thumb's round ends. */
export const MID = 12;
/** Set in app/effort.css. */
export const COLORS = [
  '--water', '--water-deep', '--foam', '--foam-light', '--nozzle',
  '--beam-edge', '--beam', '--beam-bright', '--beam-core',
  '--gold-edge', '--gold', '--gold-bright',
  '--silver-edge', '--silver', '--silver-bright', '--silver-core',
] as const;
export type Colors = Readonly<Record<(typeof COLORS)[number], string>>;

export interface Jet {
  readonly from: number;
  readonly to: number;
  /** 0 to 1. */
  readonly power: number;
}

/** Half the jet's height at `x`: a cone, its edge trembling as water runs by. */
function half(x: number, jet: Jet, t: number, side: number): number {
  const along = (x - jet.from) / Math.max(1, jet.to - jet.from);
  const run = x - t * (220 + 300 * jet.power);
  const tremble = Math.sin(run / 9 + side) * 0.5 + Math.sin(run / 23 + side * 2) * 0.7;
  return 1.6 + along * (2.4 + 6.4 * jet.power + tremble * (0.4 + jet.power));
}

export function drawJet(pen: CanvasRenderingContext2D, jet: Jet, t: number, colors: Colors) {
  const { from, to, power } = jet;
  /** A long wedge between two heights, as shares of the jet's half height. */
  const wedge = (top: number, bottom: number, start = from) => {
    pen.beginPath();
    pen.moveTo(start, MID);
    for (let x = start; x <= to; x += 3) pen.lineTo(x, MID + top * half(x, jet, t, 1));
    pen.lineTo(to, MID + top * half(to, jet, t, 1));
    for (let x = to; x >= start; x -= 3) pen.lineTo(x, MID + bottom * half(x, jet, t, -1));
    pen.fill();
  };
  pen.fillStyle = colors['--water'];
  wedge(-1, 1);
  // Two darker folds in it, swaying a little.
  pen.fillStyle = colors['--water-deep'];
  const sway = Math.sin(t * 5) * 0.06;
  wedge(-0.46 + sway, -0.2 + sway, from + (to - from) * 0.12);
  wedge(0.38 - sway, 0.72 - sway, from + (to - from) * 0.28);
  // Streaks of light, faster than the edges: this is what makes it shoot.
  pen.strokeStyle = colors['--foam-light'];
  const span = to - from;
  for (let i = 0; i < 3 + power * 6; i++) {
    const long = 7 + ((i * 37) % 15);
    const x = from + ((i * 61 + t * (300 + 420 * power + i * 23)) % (span + long)) - long;
    const [start, end] = [Math.max(from + 6, x), Math.min(to, x + long)];
    if (end <= start) continue;
    const lane = ((i % 4) - 1.5) * 0.5;
    pen.lineWidth = 1 + 0.5 * power;
    pen.globalAlpha = 0.75;
    pen.beginPath();
    pen.moveTo(start, MID + lane * half(start, jet, t, 1));
    pen.lineTo(end, MID + lane * half(end, jet, t, 1));
    pen.stroke();
  }
  pen.globalAlpha = 1;
  pen.fillStyle = colors['--nozzle'];
  pen.beginPath();
  pen.roundRect(from - 8, MID - 5, 7, 10, 2.5);
  pen.roundRect(from - 2, MID - 3, 5, 6, 1.5);
  pen.fill();
}

export function drawFoam(pen: CanvasRenderingContext2D, jet: Jet, t: number, colors: Colors) {
  const puffs = foam({ x: jet.to + MID, y: MID }, jet.power, t);
  for (const [color, share] of [['--foam', 1], ['--foam-light', 0.62]] as const) {
    pen.fillStyle = colors[color];
    pen.beginPath();
    for (const { x, y, r } of puffs) {
      pen.moveTo(x + r * share, y);
      // The light sits a little high, as if from above.
      pen.arc(x, y - (1 - share) * r * 0.5, r * share, 0, Math.PI * 2);
    }
    pen.fill();
  }
}

/** A round drop with a tail where it came from. */
export function drawDrops(pen: CanvasRenderingContext2D, drops: readonly Drop[], colors: Colors) {
  for (const { x, y, vx, vy, r, life, from } of drops) {
    pen.globalAlpha = Math.min(1, (life / from) * 2.5);
    const way = Math.atan2(vy, vx);
    pen.fillStyle = colors['--water'];
    pen.beginPath();
    pen.arc(x, y, r, way - Math.PI / 2, way + Math.PI / 2);
    pen.lineTo(x - Math.cos(way) * r * 2.4, y - Math.sin(way) * r * 2.4);
    pen.fill();
    pen.fillStyle = colors['--foam-light'];
    pen.beginPath();
    pen.arc(x + r * 0.1, y - r * 0.3, r * 0.32, 0, Math.PI * 2);
    pen.fill();
  }
  pen.globalAlpha = 1;
}
