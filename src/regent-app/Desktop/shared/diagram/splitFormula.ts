// Takes a formula apart the way one reads it: an equation into its sides, a side
// into its terms, a fraction into top and bottom, down to single letters. Given
// numbers for the letters, every part can also say what it is worth.
import { BIG_NAMES, CALLS, factorial, isRelation, SIGN, summed, TIMES } from './formulaWorth';
import { plainSign, SIGNS, tokensOf } from './texSigns';

/** What the letters stand for. */
export type Given = ReadonlyMap<string, number>;
export type Worth = (given: Given) => number[];
export interface Part {
  /** The part as TeX. */
  tex: string;
  /** How it hangs on the part above it: "top", "times", "under the root". */
  role: string;
  /** What it is itself: "fraction", "square root"; empty for a letter or a number. */
  what: string;
  kids: Part[];
  /** Its value or values (after ± there are two); none when it has no number. */
  worth: Worth;
}

const none: Worth = () => [];
export const fine = (all: number[]) => [...new Set(all.filter(Number.isFinite).map((v) => (Math.abs(v) < 1e-12 ? 0 : v)))].slice(0, 4);
const pairs = (a: Worth, b: Worth, f: (x: number, y: number) => number | number[]): Worth => (given) => {
  const right = b(given);
  return fine(a(given).flatMap((x) => right.flatMap((y) => f(x, y))));
};
const each = (a: Worth, f: (x: number) => number | number[]): Worth => (given) => fine(a(given).flatMap(f));
const as = (role: string, p: Part): Part => ({ ...p, role });
/** Deeper than this nobody reads, and a broken formula ends here. */
const DEEPEST = 40;

export function splitFormula(text: string): Part {
  const tokens = tokensOf(text).slice(0, 600);
  let [i, deep] = [0, 0];
  /** Inside an integral, "d" and a letter end what is added up. */
  let summing = 0;
  const now = (): string => {
    while (/^\s+$/.test(tokens[i] ?? '')) i++;
    const t = tokens[i] ?? '';
    return t[0] === '\\' && t.length > 1 ? (SIGNS[t.slice(1)] ?? t) : t;
  };
  const next = () => { const t = now(); i++; return t; };
  const since = (at: number) => tokens.slice(at, i).join('').trim();
  const part = (at: number, what: string, kids: Part[], worth: Worth = none): Part => ({ tex: since(at), role: '', what, kids, worth });
  const letter = (at: number, what = ''): Part => {
    const key = plainSign(since(at));
    return part(at, what, [], (given) => { const v = given.get(key) ?? { π: Math.PI, e: Math.E }[key]; return v === undefined ? [] : [v]; });
  };
  const over = (end: string) => { const t = now(); return t === '' || t === end || t === '}' || t === ')' || t === ']'; };
  /** Past one pair of brackets, whatever is in it. */
  const skip = (open: string, close: string) => {
    if (now() !== open) return void i++;
    let n = 0;
    do { const t = tokens[i++]; n += t === open ? 1 : t === close ? -1 : 0; } while (n > 0 && i < tokens.length);
  };
  const isAlong = () => summing > 0 && now() === 'd' && /^(?:[A-Za-z]|\\[a-z]+)$/.test(tokens[i + 1] ?? '');

  const relation = (end: string): Part => {
    if (++deep > DEEPEST) { i = tokens.length; deep--; return part(i, '', []); }
    const at = i;
    const sides = [sum(end)];
    const signs: string[] = [];
    while (!over(end) && (isRelation(now()) || now() === ',')) { signs.push(next()); sides.push(sum(end)); }
    deep--;
    if (sides.length === 1) return sides[0];
    const same = signs.every((s) => s === '=' || s === '≈');
    // A letter alone gets its value from the other side.
    const other = (p: Part): Worth => (given) => { const own = p.worth(given); return own.length > 0 ? own : (sides.map((o) => (o === p ? [] : o.worth(given))).find((v) => v.length > 0) ?? []); };
    const role = (k: number) => (sides.length === 2 && signs[0] !== ',' ? ['left side', 'right side'][k] : k === 0 ? 'start with' : signs[k - 1] === ',' ? 'and' : 'then');
    return part(at, signs.every((s) => s === ',') ? 'list' : same ? 'equation' : signs.some((s) => /[<>≤≥≠]/.test(s)) ? 'inequality' : 'statement', sides.map((p, k) => as(role(k), same && p.kids.length === 0 ? { ...p, worth: other(p) } : p)));
  };
  const sum = (end: string): Part => {
    const at = i;
    const terms: Part[] = [];
    const first = SIGN[now()] === undefined ? '' : next();
    for (let sign = first; ; sign = next()) {
      terms.push(as(sign === '' ? 'start with' : SIGN[sign], product(end)));
      if (over(end) || SIGN[now()] === undefined) break;
    }
    if (terms.length === 1) {
      const [p] = terms;
      return first === '' || first === '+' ? as('', p) : { ...as('', p), tex: since(at), worth: each(p.worth, (v) => (first === '−' ? -v : [v, -v])) };
    }
    const add = (by: string) => (x: number, y: number) => ({ minus: x - y, 'plus or minus': [x + y, x - y], 'minus or plus': [x - y, x + y] })[by] ?? x + y;
    return part(at, terms.length === 2 && terms[1].role === 'minus' ? 'difference' : 'sum', terms, terms.reduce<Worth>((sofar, p) => pairs(sofar, p.worth, add(p.role)), () => [0]));
  };
  const product = (end: string): Part => {
    const at = i;
    const all: Part[] = [];
    let by = '';
    while (!over(end) && !isRelation(now()) && SIGN[now()] === undefined && now() !== ',' && !isAlong()) {
      if (TIMES[now()] !== undefined) { by = TIMES[next()]; continue; }
      const p = factor(end);
      if (p.tex !== '') all.push(as(all.length === 0 ? 'start with' : by || 'times', p));
      by = '';
    }
    if (all.length <= 1) return as('', all[0] ?? part(i, '', []));
    const worth = all.reduce<Worth>((sofar, p) => pairs(sofar, p.worth, (x, y) => (p.role === 'divided by' ? x / y : x * y)), () => [1]);
    return part(at, all.length === 2 && all[1].role === 'divided by' ? 'quotient' : 'product', all, worth);
  };
  /** What stands between braces, or the one thing that follows. */
  const group = (): Part => {
    if (now() !== '{') return ++deep > DEEPEST ? relation('') : (() => { const p = atom(''); deep--; return p; })();
    i++;
    const p = relation('}');
    if (now() === '}') i++;
    return p;
  };
  /** One thing with its small letters high and low. */
  const factor = (end: string): Part => {
    const at = i;
    let p = atom(end);
    for (;;) {
      const t = now();
      if (t === '_') { i++; skip('{', '}'); p = p.kids.length === 0 ? letter(at) : { ...p, tex: since(at) }; }
      else if (t === '^') {
        i++;
        if (now() === '°' || (now() === '{' && SIGNS[(tokens[i + 1] ?? '').slice(1)] === '°')) { skip('{', '}'); p = { ...p, tex: since(at), worth: each(p.worth, (v) => (v * Math.PI) / 180) }; continue; }
        const high = group();
        p = part(at, { 2: 'square', 3: 'cube' }[high.tex] ?? 'power', [as('base', p), as('exponent', high)], pairs(p.worth, high.worth, (x, y) => x ** y));
      } else if (t === '!') { i++; p = part(at, 'factorial', [as('of', p)], each(p.worth, factorial)); }
      else if (t === '′' || t === "'") { i++; p = { ...p, tex: since(at), what: 'how fast it changes', worth: none }; }
      else if (t === '%') { i++; p = { ...p, tex: since(at), worth: each(p.worth, (v) => v / 100) }; }
      else if (t === '°') { i++; p = { ...p, tex: since(at), worth: each(p.worth, (v) => (v * Math.PI) / 180) }; }
      else return p;
    }
  };
  /** What stands low and high at a sum, an integral, a limit or a function. */
  const ends = (): readonly [Part | undefined, Part | undefined] => {
    let [low, high]: (Part | undefined)[] = [undefined, undefined];
    while (now() === '_' || now() === '^') { if (next() === '_') low = group(); else high = group(); }
    return [low, high];
  };
  const atom = (end: string): Part => {
    const at = i;
    const t = next();
    const [close, name] = [{ '(': ')', '[': ']', '|': '|' }[t], t.replace(/^\\/, '')];
    if (t === '{') { i--; return group(); }
    if (close !== undefined) {
      const p = relation(close);
      if (now() === close) i++;
      return t === '|' ? part(at, 'absolute value', [as('of', p)], each(p.worth, Math.abs)) : { ...p, tex: since(at) };
    }
    if (/^\d/.test(t)) return part(at, '', [], () => [Number(t.replace(/,/g, ''))]);
    if (t[0] !== '\\') {
      // f(x) is one thing, a(b + c) is a product.
      if (/^[fghPFG]$/.test(t) && now() === '(') { skip('(', ')'); return letter(at, t === 'P' ? 'chance' : 'function'); }
      return letter(at);
    }
    if (t.startsWith('\\begin')) return part(at, /cases/.test(t) ? 'cases' : 'matrix', []);
    if (/^[dt]?frac$/.test(name)) {
      const [a, b] = [group(), group()];
      if (/^(?:d|\\partial)/.test(a.tex) && /^(?:d|\\partial)\s*[A-Za-z]/.test(b.tex)) return part(at, 'how fast it changes', []);
      return part(at, 'fraction', [as('top', a), as('bottom', b)], pairs(a.worth, b.worth, (x, y) => x / y));
    }
    if (name === 'binom') { const [a, b] = [group(), group()]; return part(at, 'ways to choose', [as('out of', a), as('choose', b)], pairs(a.worth, b.worth, (n, k) => factorial(n) / factorial(k) / factorial(n - k))); }
    if (name === 'sqrt') {
      let nth: Part | undefined;
      if (now() === '[') { i++; nth = relation(']'); i++; }
      const p = group();
      if (nth === undefined) return part(at, 'square root', [as('under the root', p)], each(p.worth, Math.sqrt));
      return part(at, 'root', [as('under the root', p), as('which root', nth)], pairs(p.worth, nth.worth, (x, n) => (x < 0 && n % 2 === 1 ? -((-x) ** (1 / n)) : x ** (1 / n))));
    }
    if (Object.hasOwn(BIG_NAMES, name)) return big(at, name, end);
    if (Object.hasOwn(CALLS, name)) return call(at, name, end);
    if (/^(?:vec|bar|hat|tilde|dot|overline|overrightarrow)$/.test(name)) { skip('{', '}'); return letter(at, /vec|arrow/.test(name) ? 'vector' : /bar|line/.test(name) ? 'average' : ''); }
    if (/^(?:text|math[a-z]+|operatorname|ce)$/.test(name)) { skip('{', '}'); return letter(at); }
    return letter(at);
  };
  /** A function such as the sine, with what it is taken of. */
  const call = (at: number, name: string, end: string): Part => {
    const [what, f] = CALLS[name];
    const [low, high] = ends();
    const from = i;
    let p = part(from, '', []);
    if (/^[({[\\|]/.test(now())) p = factor(end);
    // Without brackets it takes the letters and numbers that follow: sin 2x.
    else for (const all: Part[] = []; /^(?:\d|\p{L})/u.test(now()) && !isAlong(); ) {
      const q = factor(end);
      all.push(as(all.length === 0 ? 'start with' : 'times', q));
      p = all.length === 1 ? as('', q) : part(from, 'product', [...all], pairs(p.worth, q.worth, (x, y) => x * y));
    }
    const main = low === undefined ? each(p.worth, f) : pairs(p.worth, low.worth, (x, b) => Math.log(x) / Math.log(b));
    const kids = [as('of', p), ...(low ? [as('with base', low)] : []), ...(high ? [as('to the power', high)] : [])];
    return part(at, what, kids, high === undefined ? main : pairs(main, high.worth, (x, y) => x ** y));
  };
  /** A sum, a product, an integral or a limit, with everything that belongs to it. */
  const big = (at: number, name: string, end: string): Part => {
    const [low, high] = ends();
    const adds = name.includes('int');
    summing += adds ? 1 : 0;
    const body = adds ? sum(end) : product(end);
    summing -= adds ? 1 : 0;
    let along = '';
    if (adds && now() === 'd') { i++; along = plainSign(next()); }
    const [what, from, inner] = BIG_NAMES[name];
    const kids = [...(low ? [as(from, low)] : []), ...(high ? [as('to', high)] : []), as(inner, body)];
    return part(at, what, kids, name === 'lim' ? none : (given) => fine(summed(name, along, low, high, body, given)));
  };

  const all = relation('');
  // Something left over that nobody could read: shown whole, not taken apart.
  return now() === '' ? all : { tex: tokens.join('').trim(), role: '', what: '', kids: [], worth: none };
}
