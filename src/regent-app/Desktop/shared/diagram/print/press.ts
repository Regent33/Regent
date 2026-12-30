// The press: lays a diagram out in Regent's dots. Everything stands on one grid,
// so dots of neighbours fall on each other and never clash. The sheet measures
// itself, so nothing can be cut off. What comes out is data, a Print: alive.ts
// draws its dots on a canvas and keeps them moving, the words lie over them.
import { outside, width } from './lines';

export const P = 8;
export type Tone = 'ink' | 'soft' | 'sea' | 'paper';
export const TONES: readonly Tone[] = ['ink', 'soft', 'sea', 'paper'];
export type At = readonly [number, number];
type Box = readonly [number, number, number, number];
/** Puts a dot where it is right now. */
export type Pen = (x: number, y: number, size: number, tone?: Tone) => void;

const COLOR: Record<Tone, string> = { ink: 'var(--text-primary)', soft: 'var(--text-tertiary)', sea: 'var(--accent)', paper: 'var(--paper)' };
/** Words in teal stand in its deeper shade: small letters need the contrast. */
const LETTERS: Record<Tone, string> = { ...COLOR, sea: 'var(--accent-hover, var(--accent))' };
const n1 = (v: number) => String(Math.round(v * 10) / 10);
export const esc = (s: string) => s.replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c] ?? c);
/** "CH3" as C, H and a small low 3. */
const subscripts = (s: string) => esc(s).replace(/(?<=[A-Za-z)])(\d+)/g, '<tspan baseline-shift="sub" font-size="72%">$1</tspan>');
export const clamp = (v: number, lo = 0, hi = 1) => Math.min(hi, Math.max(lo, v));

/** Numbers per dot: x, y, size, tone, and for a dot a signal runs through, how
 * far along its row it lies and how long that row is. */
export const STRIDE = 6;

/** What appears together, and is lit together. */
export interface Piece {
  readonly dots: Float32Array;
  /** Paper laid over what came before, under these dots. */
  readonly cover?: string;
  /** What moves by itself, drawn for each moment (in seconds). */
  readonly live: readonly ((t: number, pen: Pen) => void)[];
  /** Filled shapes and words, as SVG. */
  readonly over: string;
  readonly texts: readonly { text: string; box: Box }[];
  readonly middle: At;
}
export interface Print {
  readonly box: Box;
  readonly pieces: readonly Piece[];
}

export interface Say {
  size?: number;
  weight?: number;
  anchor?: 'start' | 'middle' | 'end';
  tone?: Tone;
  /** Paper around the letters, so dots under them never touch them. */
  clear?: boolean;
  /** A chemical formula: the counts sit low and small. */
  chem?: boolean;
  italic?: boolean;
  /** Letters of one width, for code. */
  mono?: boolean;
}

const EMPTY = (): [number, number, number, number] => [Infinity, Infinity, -Infinity, -Infinity];

export class Sheet {
  private readonly pieces: Piece[] = [];
  private dots: number[] = [];
  private moving: ((t: number, pen: Pen) => void)[] = [];
  private marks = '';
  private under = '';
  private words = '';
  private texts: { text: string; box: Box }[] = [];
  /** Where no dot may lie under letters: middle and size. */
  private holes: (readonly [number, number, number, number])[] = [];
  private edge = EMPTY();
  private here = EMPTY();

  /** Keeps room on the sheet: for what moves, or stands outside of the dots. */
  grow(l: number, t: number, r: number, b: number): void {
    for (const e of [this.edge, this.here]) [e[0], e[1], e[2], e[3]] = [Math.min(e[0], l), Math.min(e[1], t), Math.max(e[2], r), Math.max(e[3], b)];
  }
  /** `size` 1 is a dot that touches its neighbours. */
  dot(x: number, y: number, size: number, tone: Tone = 'ink', along = -1, long = 0): void {
    if (!(size > 0.03)) return;
    this.dots.push(x, y, Math.min(size, 3), TONES.indexOf(tone), along, long);
    this.grow(x - P / 2, y - P / 2, x + P / 2, y + P / 2);
  }
  /** Something that moves: `draw` puts its dots down for each moment. */
  live(box: Box, draw: (t: number, pen: Pen) => void): void {
    this.moving.push(draw);
    this.grow(...box);
  }
  /** Every place of the grid in a box; `size` says how big its dot is. */
  field([l, t, r, b]: Box, size: (x: number, y: number) => number | readonly [number, Tone], tone: Tone = 'ink'): void {
    for (let y = Math.ceil(t / P) * P; y <= b; y += P) {
      for (let x = Math.ceil(l / P) * P; x <= r; x += P) {
        const s = size(x, y);
        if (typeof s === 'number') this.dot(x, y, s, tone);
        else this.dot(x, y, s[0], s[1]);
      }
    }
  }
  /** A row of dots along a line, and at its end, with `arrow`, a head of dots.
   * A signal runs along every arrow, and along other rows that `flow`. */
  row(line: readonly At[], { size = 0.34, tone = 'ink', arrow = false, every = P, grow = 0, flow = arrow }: { size?: number; tone?: Tone; arrow?: boolean; every?: number; grow?: number; flow?: boolean } = {}): void {
    const legs = line.slice(1).map((b, i) => Math.hypot(b[0] - line[i][0], b[1] - line[i][1]));
    const all = legs.reduce((a, b) => a + b, 0);
    const count = Math.max(1, Math.round((all - (arrow ? 6 : 0)) / every));
    let [leg, gone] = [0, 0];
    for (let i = 0; i <= count - (arrow ? 1 : 0); i++) {
      const want = (all * i) / count;
      while (leg < legs.length - 1 && gone + legs[leg] < want) gone += legs[leg++];
      const k = legs[leg] === 0 ? 0 : (want - gone) / legs[leg];
      const [a, b] = [line[leg], line[leg + 1]];
      this.dot(a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, size + grow * (i / count), tone, flow ? want : -1, all);
    }
    if (arrow) this.head(line, tone, all);
  }
  private head(line: readonly At[], tone: Tone, all: number): void {
    const tip = line[line.length - 1];
    let back = line[line.length - 2];
    for (let i = line.length - 2; i >= 0 && Math.hypot(tip[0] - back[0], tip[1] - back[1]) < 14; i--) back = line[i];
    const long = Math.hypot(tip[0] - back[0], tip[1] - back[1]) || 1;
    const [ux, uy] = [(tip[0] - back[0]) / long, (tip[1] - back[1]) / long];
    for (const [along, side, s] of [[0, 0, 0.86], [-6.5, 5.5, 0.76], [-6.5, -5.5, 0.76], [-13, 11, 0.6], [-13, -11, 0.6], [-7, 0, 0.5]] as const) {
      this.dot(tip[0] + ux * along - uy * side, tip[1] + uy * along + ux * side, s, tone, all + along, all);
    }
  }
  /** Room for words, with dots around it that fade away outward. */
  chip(cx: number, cy: number, w: number, h: number, { fill, r = Math.min(h / 2, 24), reach = 34, strong = 0.8, tone }: { fill?: Tone; r?: number; reach?: number; strong?: number; tone?: Tone } = {}): void {
    if (fill !== undefined) this.marks += `<rect x="${n1(cx - w / 2)}" y="${n1(cy - h / 2)}" width="${n1(w)}" height="${n1(h)}" rx="${n1(r)}" fill="${COLOR[fill]}"/>`;
    this.grow(cx - w / 2, cy - h / 2, cx + w / 2, cy + h / 2);
    this.field([cx - w / 2 - reach, cy - h / 2 - reach, cx + w / 2 + reach, cy + h / 2 + reach], (x, y) => {
      const d = outside(x, y, cx, cy, w, h, r);
      return d < 1 || d > reach ? 0 : strong * (1 - d / reach) ** 1.35;
    }, tone ?? fill ?? 'ink');
  }
  /** A disc of dots: full in the middle, fading at its edge. */
  disc(cx: number, cy: number, r: number, { tone = 'ink' as Tone, strong = 0.95, soft = 22 } = {}): void {
    this.field([cx - r, cy - r, cx + r, cy + r], (x, y) => strong * clamp((r - Math.hypot(x - cx, y - cy)) / soft), tone);
  }
  text(x: number, y: number, s: string, { size = 17, weight = 560, anchor = 'middle', tone = 'ink', clear = true, chem = false, italic = false, mono = false }: Say = {}): void {
    const w = mono ? s.length * size * 0.6 : width(s, size, weight);
    const l = anchor === 'middle' ? x - w / 2 : anchor === 'end' ? x - w : x;
    this.grow(l, y - size * 0.6, l + w, y + size * 0.6);
    this.texts.push({ text: s, box: [l, y - size * 0.5, l + w, y + size * 0.5] });
    if (clear) this.holes.push([l + w / 2, y, w, size * 0.84]);
    const look = `${mono ? ` class="mono" textLength="${n1(w)}"` : ''}${clear ? ' data-clear=""' : ''}${italic ? ' font-style="italic"' : ''}`;
    this.words += `<text x="${n1(x)}" y="${n1(y + size * 0.35)}" text-anchor="${anchor}" font-size="${n1(size)}" font-weight="${weight}" fill="${LETTERS[tone]}"${look}>${chem ? subscripts(s) : esc(s)}</text>`;
  }
  /** Lines around a middle height. */
  lines(x: number, y: number, all: readonly string[], say: Say = {}, lead = 1.24): void {
    const step = (say.size ?? 17) * lead;
    all.forEach((line, i) => this.text(x, y + (i - (all.length - 1) / 2) * step, line, say));
  }
  /** Paper under the dots of this piece, over what was printed before. */
  cover(path: string): void {
    this.under += path;
  }
  /** A filled shape under the words; `path` is SVG path data. */
  mark(path: string, tone: Tone, box?: Box): void {
    this.marks += `<path d="${path}" fill="${COLOR[tone]}"/>`;
    if (box !== undefined) this.grow(...box);
  }
  /** What appears together. */
  part(draw: () => void): void {
    this.here = EMPTY();
    draw();
    const [l, t, r, b] = this.here;
    if (l > r) return;
    this.clearWords();
    this.pieces.push({
      dots: new Float32Array(this.dots), live: this.moving, over: this.marks + this.words, texts: this.texts, middle: [(l + r) / 2, (t + b) / 2],
      ...(this.under === '' ? {} : { cover: this.under }),
    });
    [this.dots, this.moving, this.texts, this.holes, this.marks, this.words, this.under] = [[], [], [], [], '', '', ''];
  }
  /** Dots make room for the words of their own piece, softly. */
  private clearWords(): void {
    if (this.holes.length === 0) return;
    for (let i = 0; i < this.dots.length; i += STRIDE) {
      for (const [cx, cy, w, h] of this.holes) this.dots[i + 2] *= clamp((outside(this.dots[i], this.dots[i + 1], cx, cy, w, h, 5) - 2) / 6);
    }
  }
  print(): Print {
    const [l, t, r, b] = this.edge;
    const pad = 10;
    return { box: [l - pad, t - pad, r - l + 2 * pad, b - t + 2 * pad], pieces: this.pieces };
  }
}
