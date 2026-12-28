// Ultra: Max's beam goes silver-white and calm, and parts into strands, one
// for each agent at work: they leave as one, go their own way and come back
// together at the thumb, where the work is checked. Every strand has a thin
// teal edge and carries a light. Called by EffortWater every frame.
import { type Colors, type Jet, MID } from './drawWater';
import { placeOf } from './levels';

export interface Strand {
  /** How far from the line it runs where it is furthest. */
  readonly off: number;
  /** Its own time, so no two sway alike. */
  readonly own: number;
}

/** There is more room over the line than under it (the levels' names). */
export const STRANDS: readonly Strand[] = [
  { off: -25, own: 0.4 },
  { off: -14.5, own: 2.7 },
  { off: -4, own: 4.6 },
  { off: 4.5, own: 1.5 },
  { off: 11, own: 3.6 },
];

const clamp = (n: number) => Math.min(1, Math.max(0, n));

/** How far the silver has come along the beam: none at Max, all at Ultra. */
export const silverAt = (place: number): number => {
  const step = placeOf('ultra') - placeOf('max');
  return clamp((place - placeOf('max') - 0.16 * step) / (0.64 * step));
};

/** The same colors with Ultra's silver for the beam's. */
export const silvery = (colors: Colors): Colors => ({
  ...colors,
  '--beam-edge': colors['--silver-edge'],
  '--beam': colors['--silver'],
  '--beam-bright': colors['--silver-bright'],
  '--beam-core': colors['--silver-core'],
  '--gold': colors['--silver'],
  '--gold-bright': colors['--silver-bright'],
});

/** How far the strands are apart, 0 to 1, at a place along the beam. */
const apart = (place: number): number => Math.sin(Math.PI * clamp(place)) ** 1.5;

/** A strand's height at a place along the beam. */
export const strandAt = ({ off, own }: Strand, place: number, t: number): number =>
  MID + apart(place) * (off + 2.2 * Math.sin(place * 8 - t * 1.6 + own) + 0.8 * Math.sin(place * 17 - t * 2.5 + own * 2));

/** Outside in: a thin edge, the strand, its bright middle, its core. */
const LAYERS = [
  ['--silver-edge', 1, 0.7],
  ['--silver', 1, 0],
  ['--silver-bright', 0.72, 0],
  ['--silver-core', 0.4, 0],
] as const;

export function drawStrands(pen: CanvasRenderingContext2D, jet: Jet, t: number, colors: Colors) {
  const { from } = jet;
  const span = jet.to + MID - from;
  const breath = 1 + 0.07 * Math.sin(t * 2.2);
  /** Thick where they are one, thin where each is on its own. */
  const half = (place: number) => (5.6 - 3.9 * apart(place)) * breath;
  for (const [color, share, edge] of LAYERS) {
    pen.fillStyle = colors[color];
    // Only the outermost layer glows.
    pen.shadowColor = colors['--silver'];
    pen.shadowBlur = edge > 0 ? 16 : 0;
    pen.beginPath();
    for (const strand of STRANDS) {
      const side = (x: number, way: number) =>
        pen.lineTo(from + x, strandAt(strand, x / span, t) + way * (half(x / span) * share + edge));
      pen.moveTo(from, MID);
      for (let x = 0; x <= span; x += 3) side(x, -1);
      for (let x = span; x >= 0; x -= 3) side(x, 1);
      pen.closePath();
    }
    // Where they leave, a ball of light that hardly moves.
    pen.moveTo(from + 10, MID);
    pen.arc(from, MID, 9 * share * breath + edge, 0, Math.PI * 2);
    pen.fill();
  }
  pen.shadowBlur = 0;
  STRANDS.forEach((strand, i) => {
    // The light it carries to the thumb. It grows as it leaves and shrinks as it arrives.
    const place = (t * (0.26 + 0.03 * i) + i * 0.37 + 0.3) % 1;
    const y = strandAt(strand, place, t);
    const grown = Math.sin(Math.PI * place) ** 0.5;
    for (const [color, size, glow] of [['--silver-edge', 4.1, 10], ['--silver-core', 3.1, 0]] as const) {
      pen.fillStyle = colors[color];
      pen.shadowColor = colors['--silver-edge'];
      pen.shadowBlur = glow;
      pen.beginPath();
      pen.arc(from + place * span, y, size * grown, 0, Math.PI * 2);
      pen.fill();
    }
  });
  pen.shadowBlur = 0;
}

/** The flames of Ultra's aura: where each stands, how tall and how wide. */
const FLAMES = [[-17, 13, 6], [-8, 22, 6.5], [2, 31, 7.5], [11, 20, 6.5], [18, 12, 6]] as const;

/** Round the thumb: Max's flames, gone silver, smooth and slow. */
export function drawCalm(pen: CanvasRenderingContext2D, x: number, t: number, colors: Colors) {
  /** How high the aura stands at `at` px from the thumb's middle. */
  const high = (at: number, share: number): number => {
    const flames = FLAMES.map(([foot, tall, wide], i) => {
      const lean = foot + 2.2 * Math.sin(t * 1.1 + i * 1.9);
      const lick = tall * (1 + 0.16 * Math.sin(t * 1.7 + i * 2.6));
      return lick * Math.exp(-Math.abs(at - lean * share) / (wide * share));
    });
    return 8 + share * Math.hypot(...flames);
  };
  pen.shadowColor = colors['--silver'];
  for (const [color, share, glow] of [['--silver-edge', 1, 18], ['--silver', 0.96, 0], ['--silver-bright', 0.74, 0], ['--silver-core', 0.48, 0]] as const) {
    pen.fillStyle = colors[color];
    pen.shadowBlur = glow;
    const wide = 24 * share;
    pen.beginPath();
    pen.moveTo(x - wide, MID);
    for (let at = -wide; at <= wide; at += 1) {
      const round = Math.sqrt(Math.max(0, 1 - (at / wide) ** 2));
      pen.lineTo(x + at, MID - high(at, share) * round);
    }
    // Under the thumb it only shows as a rim.
    pen.ellipse(x, MID, wide, 14 * share, 0, 0, Math.PI);
    pen.fill();
  }
  pen.shadowBlur = 0;
}
