// XHigh: a blue beam of energy instead of water. A ball of light gathers where
// the nozzle was and fires a thick beam, white at the core, that bursts against
// the thumb. `charge` grows it out of the water: 1 is whole. Max is the same
// beam gone gold and a little thicker, with an aura and lightning (drawMax).
// Called by EffortWater every frame.
import { type Colors, type Jet, MID } from './drawWater';
import { powerOf } from './levels';
import type { Drop } from './water';

/** Outside in: the glow, the beam, its bright middle, its white core. */
const LAYERS = [
  ['--beam-edge', 1],
  ['--beam', 0.8],
  ['--beam-bright', 0.56],
  ['--beam-core', 0.34],
] as const;

/** How far the gold has come along the beam, 0 to 1: none at XHigh, all at Max. */
export const goldAt = (power: number): number => {
  const [starts, whole] = [powerOf('xhigh') + 0.04, powerOf('max') - 0.05];
  return Math.min(1, Math.max(0, (power - starts) / (whole - starts)));
};

/** The same colors with Max's gold for the beam's blue. */
export const golden = (colors: Colors): Colors => ({
  ...colors,
  '--beam-edge': colors['--gold-edge'],
  '--beam': colors['--gold'],
  '--beam-bright': colors['--gold-bright'],
});

/** Half the beam's height at `x`. Swells race along it to the right. */
function half(x: number, jet: Jet, t: number, side: number): number {
  const flicker = Math.sin((x - t * 900) / 10 + side) * 0.9 + Math.sin((x - t * 640) / 25 + side * 2) * 1.1;
  const swell = Math.max(0, Math.sin((x - t * 520) / 34)) ** 6 * 2.6;
  return (9.4 + flicker + swell) * Math.min(1, 0.5 + (x - jet.from) / 70);
}

/** A ball of light with rays that never sit still. Its lower side is held in,
 * so it stays off the level's name. */
function burst(pen: CanvasRenderingContext2D, x: number, size: number, rays: number, t: number) {
  pen.beginPath();
  for (let i = 0; i <= rays * 2; i++) {
    const angle = (i * Math.PI) / rays + t * 0.9;
    const reach = i % 2 ? 1 : 1.35 + 0.3 * Math.sin(t * 31 + i * 5.1) + 0.2 * Math.sin(t * 17 + i * 2.3);
    const down = Math.sin(angle) > 0 ? 0.72 : 1;
    pen.lineTo(x + Math.cos(angle) * size * reach, MID + Math.sin(angle) * size * reach * down);
  }
  pen.fill();
}

/** The flash where the gold is taking over from the blue. */
export function drawFront(pen: CanvasRenderingContext2D, x: number, t: number, colors: Colors) {
  pen.shadowColor = colors['--gold'];
  for (const [color, size] of [['--gold-bright', 15], ['--beam-core', 9]] as const) {
    pen.fillStyle = colors[color];
    pen.shadowBlur = 14;
    burst(pen, x, size, 9, t * 3);
  }
  pen.shadowBlur = 0;
}

export function drawBeam(pen: CanvasRenderingContext2D, jet: Jet, t: number, charge: number, colors: Colors) {
  const { from, to } = jet;
  const pulse = 1 + 0.08 * Math.sin(t * 23);
  for (const [color, share] of LAYERS) {
    pen.fillStyle = colors[color];
    // Only the outermost layer glows.
    pen.shadowColor = colors['--beam-edge'];
    pen.shadowBlur = share === 1 ? 22 * charge : 0;
    pen.beginPath();
    pen.moveTo(from, MID);
    for (let x = from; x <= to + MID; x += 3) pen.lineTo(x, MID - share * charge * half(x, jet, t, 1));
    for (let x = to + MID; x >= from; x -= 3) pen.lineTo(x, MID + share * charge * half(x, jet, t, 4));
    pen.fill();
    burst(pen, from, 11 * share * charge * pulse, 7, t);
    burst(pen, to + 8, 19 * share * charge * pulse, 11, -t);
  }
  pen.shadowBlur = 0;
  // Two strands wound around it.
  pen.strokeStyle = colors['--beam-bright'];
  pen.lineWidth = 1.2;
  for (const turn of [0, Math.PI]) {
    pen.beginPath();
    for (let x = from + 12; x <= to; x += 3) {
      pen.lineTo(x, MID + Math.sin((x - t * 420) / 13 + turn) * 11 * charge * Math.min(1, (x - from) / 60));
    }
    pen.stroke();
  }
  // The air it drags along.
  pen.strokeStyle = colors['--beam'];
  const span = to - from;
  for (let i = 0; i < 7; i++) {
    const long = 14 + ((i * 29) % 16);
    const x = from + ((i * 71 + t * (760 + i * 40)) % (span + long)) - long;
    const [start, end] = [Math.max(from + 14, x), Math.min(to - 8, x + long)];
    if (end <= start) continue;
    const y = MID + (i % 2 ? 1 : -1) * (14 + ((i * 13) % 5));
    pen.globalAlpha = 0.55 * charge;
    pen.beginPath();
    pen.moveTo(start, y);
    pen.lineTo(end, y);
    pen.stroke();
  }
  pen.globalAlpha = 1;
}

/** 0 to 1, always the same for the same number. */
const chance = (n: number): number => {
  const x = Math.sin(n * 127.1) * 43758.5453;
  return x - Math.floor(x);
};

/** What only Max has: flames rising round the thumb (behind the beam), and
 * lightning that jumps along it. */
export function drawAura(pen: CanvasRenderingContext2D, x: number, t: number, colors: Colors) {
  for (const [color, share] of [['--gold-edge', 1], ['--gold', 0.72], ['--gold-bright', 0.42]] as const) {
    pen.fillStyle = colors[color];
    pen.shadowColor = colors['--gold-edge'];
    pen.shadowBlur = share === 1 ? 14 : 0;
    pen.beginPath();
    const wide = 25 * share;
    pen.moveTo(x - wide, MID + 5);
    const tongues = 5;
    for (let i = 0; i < tongues; i++) {
      const left = x - wide + (i * 2 * wide) / tongues;
      const middle = 1 - Math.abs(i - 2) / 3.2;
      const tall = (15 + 19 * middle + 4 * Math.sin(t * 19 + i * 2.4) + 3 * Math.sin(t * 31 + i * 4.1)) * share;
      const lean = 2.5 * Math.sin(t * 11 + i);
      pen.quadraticCurveTo(left, MID - tall * 0.5, left + wide / tongues + lean, MID - tall);
      pen.quadraticCurveTo(left + (2 * wide) / tongues, MID - tall * 0.4, left + (2 * wide) / tongues, i === tongues - 1 ? MID + 5 : MID - 7 * share);
    }
    pen.fill();
  }
  pen.shadowBlur = 0;
}

export function drawLightning(pen: CanvasRenderingContext2D, jet: Jet, t: number, colors: Colors) {
  pen.lineJoin = 'round';
  for (let bolt = 0; bolt < 4; bolt++) {
    // Each one strikes somewhere new about 14 times a second.
    const seed = bolt * 71 + Math.floor(t * 14 + bolt / 4) * 13;
    const long = 46 + 40 * chance(seed);
    const start = jet.from + chance(seed + 1) * Math.max(0, jet.to - jet.from - long);
    const up = bolt % 2 ? 1 : -1;
    pen.beginPath();
    for (let i = 0; i <= 7; i++) {
      const arch = Math.sin((i / 7) * Math.PI);
      const off = up * (5 + arch * (up < 0 ? 17 : 9)) + (chance(seed + 5 + i) - 0.5) * 11;
      pen.lineTo(start + (long * i) / 7, MID + off);
    }
    for (const [color, wide] of [['--gold', 3], ['--beam-core', 1.2]] as const) {
      pen.strokeStyle = colors[color];
      pen.lineWidth = wide;
      pen.stroke();
    }
  }
}

/** The splash's drops, as sparks. */
export function drawSparks(pen: CanvasRenderingContext2D, drops: readonly Drop[], colors: Colors) {
  for (const [color, wide] of [['--beam', 1.5], ['--beam-core', 0.7]] as const) {
    pen.strokeStyle = colors[color];
    for (const { x, y, vx, vy, r, life, from } of drops) {
      pen.globalAlpha = Math.min(1, (life / from) * 2);
      pen.lineWidth = r * wide;
      pen.beginPath();
      pen.moveTo(x, y);
      pen.lineTo(x - vx * 0.035, y - vy * 0.035);
      pen.stroke();
    }
  }
  pen.globalAlpha = 1;
}
