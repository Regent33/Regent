// Names beside a picture: two columns, evenly spread, each with a thin row of
// dots to its place. One part of a picture is teal: the one the model marked,
// else the one that matters most.
import { wrap } from '../lines';
import type { At, Sheet, Tone } from '../press';

export interface Named { name: string; at: At; /** Which column; the nearer one when missing. */ side?: 'left' | 'right'; more?: string }
interface Room { left: number; right: number; top: number; bottom: number; /** Width of a column. */ wide?: number; size?: number }
interface Shown { mark: string; labels: boolean }

const words = (s: string) => s.toLowerCase().split(/[^a-z0-9]+/).filter((w) => w.length > 3);
const plain = (s: string) => s.toLowerCase().replace(/[^a-z0-9]/g, '').replace(/s$/, '');
/** The one that is meant by what a model wrote, else the usual one. */
export function meant(mark: string, names: readonly string[], usual: string): string {
  const m = plain(mark);
  if (m === '') return usual;
  return names.find((n) => plain(n) === m) ?? names.find((n) => plain(n).includes(m) || m.includes(plain(n))) ?? names.find((n) => words(n).some((w) => words(mark).includes(w))) ?? usual;
}

export function tags(sheet: Sheet, s: Shown, all: readonly Named[], { left, right, top, bottom, wide = 122, size = 15 }: Room, usual: string) {
  const lit = meant(s.mark, all.map((a) => a.name), usual);
  const spot = new Map<string, { y: number; lines: string[]; more: string[]; side: 'left' | 'right'; at: At }>();
  for (const side of ['left', 'right'] as const) {
    const own = all.filter((a) => (a.side ?? (a.at[0] < (left + right) / 2 ? 'left' : 'right')) === side).sort((a, b) => a.at[1] - b.at[1]);
    const rows = own.map((a) => ({ lines: wrap(a.name, wide, size, 3, 640), more: a.more === undefined ? [] : wrap(a.more, wide, 13, 3) }));
    const high = rows.map((r) => r.lines.length * size * 1.2 + r.more.length * 16 + 9);
    const y = own.map((a) => Math.min(bottom, Math.max(top, a.at[1])));
    // Push neighbours apart until each has its room.
    for (let round = 0; round < 80; round++) {
      for (let i = 1; i < y.length; i++) { const miss = (high[i - 1] + high[i]) / 2 - (y[i] - y[i - 1]); if (miss > 0) { y[i - 1] -= miss / 2; y[i] += miss / 2; } }
      if (y.length > 0) { y[0] = Math.max(y[0], top); y[y.length - 1] = Math.min(y[y.length - 1], bottom); }
    }
    for (let i = 1; i < y.length; i++) y[i] = Math.max(y[i], y[i - 1] + (high[i - 1] + high[i]) / 2);
    own.forEach((a, i) => spot.set(a.name, { ...rows[i], y: y[i], side, at: a.at }));
  }
  /** Writes a name beside the picture; called in the part it belongs to. */
  const tag = (name: string): void => {
    const p = spot.get(name);
    if (!s.labels || p === undefined) return;
    const out = p.side === 'left' ? -1 : 1;
    const x = p.side === 'left' ? left : right;
    const from: At = [x - out * 5, p.y];
    const knee: At = [x - out * 18, p.y];
    // Paper under the thin row, so it is seen on dark dots too.
    sheet.cover(strip(knee, p.at, 4.6));
    sheet.row([from, knee, p.at], { size: 0.3, tone: 'soft', every: 6 });
    sheet.dot(...p.at, name === lit ? 1.1 : 0.85, name === lit ? 'sea' : 'ink');
    const say = { size, weight: name === lit ? 700 : 600, anchor: p.side === 'left' ? 'end' : 'start' } as const;
    const mid = p.y - (p.more.length * 16) / 2;
    sheet.lines(x, mid, p.lines, say, 1.2);
    if (p.more.length > 0) sheet.lines(x, mid + (p.lines.length * size * 1.2) / 2 + (p.more.length * 16) / 2, p.more, { size: 13, tone: 'soft', anchor: say.anchor }, 1.23);
  };
  return { tag, lit, on: (name: string): boolean => name === lit, tone: (name: string, else_: Tone = 'ink'): Tone => (name === lit ? 'sea' : else_) };
}
/** A strip around a line with a round end, as SVG path data. */
function strip(a: At, b: At, r: number): string {
  const long = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
  const [nx, ny] = [(-(b[1] - a[1]) / long) * r, ((b[0] - a[0]) / long) * r];
  const at = (x: number, y: number) => `${x.toFixed(1)} ${y.toFixed(1)}`;
  return `M${at(a[0] + nx, a[1] + ny)}L${at(b[0] + nx, b[1] + ny)}A${r + 2} ${r + 2} 0 1 0 ${at(b[0] - nx, b[1] - ny)}L${at(a[0] - nx, a[1] - ny)}z`;
}
/** Small soft words under something, wrapped, the first line always at the same height. */
export function note(sheet: Sheet, x: number, top: number, words: string, wide = 132, { size = 13, tone = 'soft', weight = 560, anchor = 'middle', most = 3 }: { size?: number; tone?: Tone; weight?: number; anchor?: 'start' | 'middle' | 'end'; most?: number } = {}): number {
  const all = wrap(words, wide, size, most, weight);
  all.forEach((l, i) => sheet.text(x, top + i * size * 1.24, l, { size, tone, weight, anchor }));
  return top + all.length * size * 1.24;
}
/** A name above or below its place, with a thin row of dots between them. */
export function pin(sheet: Sheet, s: { labels: boolean }, name: string, more: string, [x, y]: At, at: At, { lit = false, wide = 132, size = 15 }: { lit?: boolean; wide?: number; size?: number } = {}): void {
  if (!s.labels) return;
  const rows = more === '' ? 0 : wrap(more, wide, 13, 3).length;
  const from: At = y < at[1] ? [x, y + (rows > 0 ? 12 + rows * 16 : 13)] : [x, y - 14];
  sheet.cover(strip(from, at, 4.6));
  sheet.row([from, at], { size: 0.3, tone: 'soft', every: 6 });
  sheet.dot(...at, lit ? 1.1 : 0.85, lit ? 'sea' : 'ink');
  sheet.text(x, y, name, { size, weight: lit ? 700 : 620 });
  if (rows > 0) note(sheet, x, y + 19, more, wide);
}
