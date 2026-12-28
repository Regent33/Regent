// Sets a formula in type the way it is printed in a book: fractions, roots,
// powers, sums, integrals, matrices, arrows over letters. Reads the usual TeX a
// model writes, and plain text too; what it doesn't know is shown as it is. Bars
// and roots are rows of dots, like every other line here.
import { BIG, SIGNS, tokensOf } from '../texSigns';
import { width } from './lines';
import { type At, type Sheet, type Tone } from './press';

/** A piece of a formula: how wide it is, how far it reaches above and below the middle line. */
export interface Box { w: number; up: number; down: number; draw: (sheet: Sheet, x: number, y: number) => void }

const RELATION = /^[=<>≤≥≠≈≡→←⇒⇔⇌∝+−±∓×÷∈⊂]$/;

const NAMED = /^\\(?:sin|cos|tan|cot|arcsin|arccos|arctan|sinh|cosh|tanh|ln|log|exp|lim)$/;
const air = (w: number): Box => ({ w, up: 0, down: 0, draw: () => undefined });
const empty: Box = { w: 0, up: 0, down: 0, draw: () => undefined };
function letters(s: string, size: number, tone: Tone, italic = false): Box {
  const sign = RELATION.test(s);
  const pad = sign ? size * 0.24 : 0;
  const w = width(s, size, 600) + 2 * pad;
  return { w, up: size * 0.56, down: size * 0.44, draw: (sheet, x, y) => sheet.text(x + pad, y, s, { size, weight: 600, anchor: 'start', tone, italic, clear: false }) };
}
function row(all: readonly Box[]): Box {
  return {
    w: all.reduce((a, b) => a + b.w, 0), up: Math.max(0, ...all.map((b) => b.up)), down: Math.max(0, ...all.map((b) => b.down)),
    draw: (sheet, x, y) => { for (const b of all) { b.draw(sheet, x, y); x += b.w; } },
  };
}
const line = (sheet: Sheet, all: readonly At[], tone: Tone, size: number) => sheet.row(all, { size: Math.min(0.34, size / 90), every: Math.min(6, size / 6), tone });

function fraction(a: Box, b: Box, size: number, tone: Tone): Box {
  const w = Math.max(a.w, b.w) + size * 0.4;
  const gap = size * 0.16;
  return {
    w: w + size * 0.16, up: a.up + a.down + gap, down: b.up + b.down + gap,
    draw: (sheet, x, y) => {
      const mid = x + (w + size * 0.16) / 2;
      a.draw(sheet, mid - a.w / 2, y - gap - a.down);
      b.draw(sheet, mid - b.w / 2, y + gap + b.up);
      line(sheet, [[mid - w / 2, y], [mid + w / 2, y]], tone, size);
    },
  };
}
function root(a: Box, size: number, tone: Tone, nth?: Box): Box {
  const [hook, up, down] = [size * 0.62, a.up + size * 0.2, a.down + size * 0.04];
  return {
    w: a.w + hook + size * 0.14, up: Math.max(up, (nth?.up ?? 0) + size * 0.5), down,
    draw: (sheet, x, y) => {
      line(sheet, [[x + size * 0.08, y + down * 0.1], [x + size * 0.28, y + down], [x + hook - size * 0.1, y - up], [x + hook + a.w + size * 0.06, y - up]], tone, size);
      a.draw(sheet, x + hook, y);
      nth?.draw(sheet, x, y - up * 0.55);
    },
  };
}
/** Small letters high and low behind something. */
function scripts(a: Box, high: Box | undefined, low: Box | undefined, size: number, tall = false): Box {
  if (high === undefined && low === undefined) return a;
  const [hy, ly] = [a.up - size * (tall ? 0.24 : 0.16), a.down - size * (tall ? 0.18 : 0.02)];
  const lean = tall ? size * 0.16 : size * 0.04;
  return {
    w: a.w + Math.max((high?.w ?? 0) + lean, (low?.w ?? 0) + size * 0.02) + (tall ? size * 0.14 : 0), up: Math.max(a.up, high ? hy + high.up : 0), down: Math.max(a.down, low ? ly + low.down : 0),
    draw: (sheet, x, y) => { a.draw(sheet, x, y); high?.draw(sheet, x + a.w + lean, y - hy); low?.draw(sheet, x + a.w + size * 0.02, y + ly); },
  };
}
/** Limits over and under a sum. */
function limits(a: Box, over: Box | undefined, under: Box | undefined, size: number): Box {
  const w = Math.max(a.w, over?.w ?? 0, under?.w ?? 0) + size * 0.12;
  const gap = size * 0.02;
  return {
    w, up: a.up + (over ? over.up + over.down + gap : 0), down: a.down + (under ? under.up + under.down + gap : 0),
    draw: (sheet, x, y) => {
      const put = (b: Box | undefined, at: number) => b?.draw(sheet, x + (w - b.w) / 2, at);
      put(a, y);
      put(over, y - a.up - gap - (over?.down ?? 0));
      put(under, y + a.down + gap + (under?.up ?? 0));
    },
  };
}
function over(a: Box, sign: string, size: number, tone: Tone): Box {
  return {
    ...a, up: a.up + size * 0.16,
    draw: (sheet, x, y) => {
      a.draw(sheet, x, y);
      const top = y - a.up - size * 0.02;
      if (sign === '→') { line(sheet, [[x, top], [x + a.w, top]], tone, size); for (const s of [-1, 1]) sheet.dot(x + a.w - size * 0.1, top + s * size * 0.08, size / 90, tone); }
      else if (sign === '—') line(sheet, [[x, top], [x + a.w, top]], tone, size);
      else sheet.text(x + a.w / 2, top - size * 0.02, sign, { size: size * 0.6, tone, clear: false });
    },
  };
}

/** Rows and columns, each cell in the middle of its own. */
function stack(rows: readonly (readonly Box[])[], size: number, left = false): Box {
  const wide = rows.reduce<number[]>((w, r) => (r.forEach((b, i) => (w[i] = Math.max(w[i] ?? 0, b.w))), w), []);
  const gap = size * 0.6;
  const high = rows.map((r) => Math.max(...r.map((b) => b.up + b.down)) + size * 0.14);
  const all = high.reduce((a, b) => a + b, 0);
  return {
    w: wide.reduce((a, b) => a + b, 0) + gap * (wide.length - 1), up: all / 2, down: all / 2,
    draw: (sheet, x, y) => {
      let top = y - all / 2;
      rows.forEach((r, k) => {
        const mid = top + (high[k] + Math.max(...r.map((b) => b.up)) - Math.max(...r.map((b) => b.down))) / 2;
        let l = x;
        r.forEach((b, i) => { b.draw(sheet, l + (left ? 0 : (wide[i] - b.w) / 2), mid); l += wide[i] + gap; });
        top += high[k];
      });
    },
  };
}
/** What stands around a matrix: round, square, straight, or one brace. */
function walled(a: Box, kind: string, size: number): Box {
  const [pad, bend] = [size * 0.34, size * (kind === 'v' ? 0 : 0.16)];
  const wall = (sheet: Sheet, x: number, y: number, way: 1 | -1) => {
    const [t, b, mid] = [y - a.up, y + a.down, y + (a.down - a.up) / 2];
    const [out, inn] = [x, x + way * bend];
    const path: At[] = kind === 'cases' ? [[inn, t], [x, t + bend], [x, mid - bend], [x - bend, mid], [x, mid + bend], [x, b - bend], [inn, b]]
      : kind === 'p' ? [[inn, t], [out, t + bend * 1.6], [out, b - bend * 1.6], [inn, b]] : [[inn, t], [out, t], [out, b], [inn, b]];
    line(sheet, path, 'ink', size);
  };
  const both = kind !== 'cases';
  return {
    w: a.w + pad * (both ? 2 : 1) + size * 0.1, up: a.up, down: a.down,
    draw: (sheet, x, y) => { a.draw(sheet, x + pad, y); wall(sheet, x + size * 0.08, y, 1); if (both) wall(sheet, x + a.w + pad * 2, y, -1); },
  };
}
/** \begin{pmatrix} 1 & 2 \\ 3 & 4 \end{pmatrix}, cases and aligned lines. */
function grid(tex: string, size: number): Box {
  const [, kind, body] = /^\\begin\{([^}]*)\}([\s\S]*)\\end/.exec(tex) ?? ['', '', ''];
  const small = kind === 'aligned' ? size : size * 0.8;
  const rows = body.split(/\\\\/).map((r) => r.split('&').map((c) => setFormula(c, small))).filter((r) => r.some((b) => b.w > 0));
  if (rows.length === 0) return empty;
  const inner = stack(rows, small, kind === 'cases' || kind === 'aligned');
  const wall = ({ pmatrix: 'p', bmatrix: 'b', vmatrix: 'v', cases: 'cases' } as Record<string, string>)[kind];
  return wall === undefined ? inner : walled(inner, wall, size);
}

/** Reads one formula into a box. `named` symbols are the ones explained below it. */
export function setFormula(tex: string, size: number, named: ReadonlySet<string> = new Set()): Box {
  const tokens = tokensOf(tex);
  let i = 0;
  const skip = () => { while (/^\s+$/.test(tokens[i] ?? '')) i++; };
  const toneOf = (s: string): Tone => (named.has(s) ? 'sea' : 'ink');
  const group = (size: number, deep: number): Box => {
    skip();
    if (tokens[i] !== '{') return atom(size, deep) ?? empty;
    i++;
    const all = run(size, deep, '}');
    i++;
    return all;
  };
  /** The words between two braces, as they are. */
  const words = (): string => {
    skip();
    if (tokens[i] !== '{') return tokens[i++] ?? '';
    let [s, open] = ['', 1];
    for (i++; i < tokens.length; i++) {
      open += tokens[i] === '{' ? 1 : tokens[i] === '}' ? -1 : 0;
      if (open === 0) break;
      s += tokens[i];
    }
    i++;
    return s.replace(/−/g, '-');
  };
  const atom = (size: number, deep: number): Box | undefined => {
    skip();
    const t = tokens[i++];
    if (t === undefined || deep > 8) return undefined;
    if (t === '{') { i--; return group(size, deep + 1); }
    const small = Math.max(size * 0.62, 11);
    if (t[0] === '\\') {
      const name = t.slice(1);
      if (name.startsWith('begin{')) return grid(t, size);
      if (name === 'binom') { const a = group(size * 0.8, deep + 1); return walled(stack([[a], [group(size * 0.8, deep + 1)]], size), 'p', size); }
      if (name === 'frac' || name === 'dfrac' || name === 'tfrac') { const s = deep > 0 ? size * 0.82 : size * 0.94; const a = group(s, deep + 1); return fraction(a, group(s, deep + 1), size, 'ink'); }
      if (name === 'sqrt') {
        let nth: Box | undefined;
        if (tokens[i] === '[') { i++; nth = run(small * 0.8, deep + 1, ']'); i++; }
        return root(group(size, deep + 1), size, 'ink', nth);
      }
      if (name === 'vec' || name === 'overrightarrow') return over(group(size, deep + 1), '→', size, 'ink');
      if (name === 'bar' || name === 'overline') return over(group(size, deep + 1), '—', size, 'ink');
      if (name === 'hat' || name === 'dot' || name === 'tilde') return over(group(size, deep + 1), { hat: '^', dot: '·', tilde: '~' }[name], size, 'ink');
      if (['text', 'mathrm', 'mathbf', 'mathit', 'operatorname', 'ce', 'mathbb'].includes(name)) return letters(words(), size, 'ink');
      if (BIG[name] !== undefined || name === 'lim') return Object.assign(letters(BIG[name] ?? 'lim', name === 'lim' ? size : size * 1.55, 'ink'), { big: name.includes('int') ? 'side' : 'over' });
      const sign = SIGNS[name];
      return letters(sign ?? `${name} `, size, sign === undefined ? 'ink' : toneOf(sign), false);
    }
    return letters(t, size, toneOf(t), /^[A-Za-z]$/.test(t));
  };
  const run = (size: number, deep: number, end?: string): Box => {
    const all: Box[] = [];
    let adds = false;
    for (skip(); i < tokens.length && tokens[i] !== end; skip()) {
      if (tokens[i] === '}' || tokens[i] === '&') { i++; continue; }
      // A little air before "dx", and around the name of a function.
      const [t, after] = [tokens[i], tokens[i + 1] ?? ''];
      if (all.length > 0 && ((t === 'd' && adds && /^(?:[A-Za-z]|\\[a-z]+)$/.test(after)) || NAMED.test(t))) all.push(air(size * 0.2));
      adds ||= /^\\i?int$/.test(t);
      const a = atom(size, deep);
      if (a === undefined) break;
      const small = Math.max(size * 0.62, 11);
      let [high, low] = [undefined, undefined] as (Box | undefined)[];
      for (skip(); tokens[i] === '^' || tokens[i] === '_'; skip()) {
        const up = tokens[i++] === '^';
        const s = group(small, deep + 1);
        if (up) high = s; else low = s;
      }
      const big = (a as Box & { big?: string }).big;
      all.push(big === 'over' ? limits(a, high, low, size) : scripts(a, high, low, size, big === 'side'));
    }
    return row(all);
  };
  return run(size, 0);
}

