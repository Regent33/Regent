// Words into lines, numbers into few letters, and ways through points: what
// the drawings measure with before they print.
import type { At } from './press';

/** Letters are measured in the App's own type; without a browser (in a test) guessed, a little wide. */
const pen = typeof document === 'undefined' ? undefined : document.createElement('canvas').getContext('2d');
const known = new Map<string, number>();
export function width(s: string, size: number, weight = 560): number {
  if (pen) {
    const key = `${weight}|${s}`;
    let one = known.get(key);
    if (one === undefined) {
      if (known.size > 4000) known.clear();
      pen.font = `${weight} 100px Archivo, sans-serif`;
      known.set(key, (one = pen.measureText(s).width / 100));
    }
    return one * size * 1.01;
  }
  let w = 0;
  for (const c of s) w += /[iljI.,:;'|!()[\]\s]/.test(c) ? 0.3 : /[ftr\-/"]/.test(c) ? 0.4 : /[mwMW@%]/.test(c) ? 0.88 : /[A-Z0-9€$£+=<>&]/.test(c) ? 0.65 : 0.56;
  return w * size * (weight >= 620 ? 1.04 : 1);
}

/** Words into lines no wider than `max`; a word too long for a line is broken. */
export function wrap(text: string, max: number, size: number, most = 4, weight = 560): string[] {
  const lines: string[] = [''];
  for (let word of text.split(/\s+/).filter(Boolean)) {
    while (width(word, size, weight) > max) {
      let cut = word.length - 1;
      while (cut > 1 && width(word.slice(0, cut), size, weight) > max) cut--;
      if (lines[lines.length - 1] !== '') lines.push('');
      lines[lines.length - 1] = word.slice(0, cut);
      lines.push('');
      word = word.slice(cut);
    }
    const last = lines[lines.length - 1];
    if (last === '') lines[lines.length - 1] = word;
    else if (width(`${last} ${word}`, size, weight) <= max) lines[lines.length - 1] = `${last} ${word}`;
    else lines.push(word);
  }
  const kept = lines.filter((l) => l !== '');
  if (kept.length <= most) return kept;
  const end = kept.slice(0, most);
  while (width(`${end[most - 1]}…`, size, weight) > max) end[most - 1] = end[most - 1].slice(0, -1).trimEnd();
  end[most - 1] += '…';
  return end;
}

/** 2.4M, 180K, 12,400, 96, 0.25: short enough to stand over a column. */
export function number(v: number): string {
  const big = Math.abs(v);
  if (big >= 1e9) return `${Math.round(v / 1e7) / 100}B`;
  if (big >= 1e6) return `${Math.round(v / 1e4) / 100}M`;
  if (big >= 1e5) return `${Math.round(v / 1e3)}K`;
  return big >= 1000 ? Math.round(v).toLocaleString('en-US') : String(Math.round(v * 100) / 100);
}

/** How far a point is outside a box with round corners (negative: inside). */
export function outside(x: number, y: number, cx: number, cy: number, w: number, h: number, r: number): number {
  const [qx, qy] = [Math.abs(x - cx) - w / 2 + r, Math.abs(y - cy) - h / 2 + r];
  return Math.hypot(Math.max(qx, 0), Math.max(qy, 0)) + Math.min(Math.max(qx, qy), 0) - r;
}

export const bezier = (a: At, b: At, c: At, d: At, many = 40): At[] =>
  Array.from({ length: many + 1 }, (_, i) => {
    const [t, u] = [i / many, 1 - i / many];
    const at = (k: 0 | 1) => u ** 3 * a[k] + 3 * u * u * t * b[k] + 3 * u * t * t * c[k] + t ** 3 * d[k];
    return [at(0), at(1)] as const;
  });

/** A filled circle, as SVG path data. */
export const circle = (cx: number, cy: number, r: number): string => `M${cx - r} ${cy}a${r} ${r} 0 1 0 ${2 * r} 0a${r} ${r} 0 1 0 ${-2 * r} 0z`;
/** A box with round corners, as SVG path data. */
export const plate = (l: number, t: number, w: number, h: number, r: number): string =>
  `M${l + r} ${t}h${w - 2 * r}a${r} ${r} 0 0 1 ${r} ${r}v${h - 2 * r}a${r} ${r} 0 0 1 ${-r} ${r}h${2 * r - w}a${r} ${r} 0 0 1 ${-r} ${-r}v${2 * r - h}a${r} ${r} 0 0 1 ${r} ${-r}z`;
/** A soft line through points, for curves of values: never above or below them. */
export function through(points: readonly At[]): At[] {
  if (points.length < 2) return [...points];
  return points.slice(1).flatMap((b, i) => {
    const a = points[i];
    const mid = (a[0] + b[0]) / 2;
    return bezier(a, [mid, a[1]], [mid, b[1]], b, 30).slice(i === 0 ? 0 : 1);
  });
}
