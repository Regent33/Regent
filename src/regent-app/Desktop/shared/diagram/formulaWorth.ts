// What the signs in a formula are called, and what sums, integrals and functions
// are worth. The parts themselves are cut in splitFormula.ts.
import type { Given, Part } from './splitFormula';
import { plainSign } from './texSigns';

export const CALLS: Record<string, readonly [string, (v: number) => number]> = {
  sin: ['sine', Math.sin], cos: ['cosine', Math.cos], tan: ['tangent', Math.tan], cot: ['cotangent', (v) => 1 / Math.tan(v)],
  arcsin: ['angle with this sine', Math.asin], arccos: ['angle with this cosine', Math.acos], arctan: ['angle with this tangent', Math.atan],
  sinh: ['hyperbolic sine', Math.sinh], cosh: ['hyperbolic cosine', Math.cosh], tanh: ['hyperbolic tangent', Math.tanh],
  ln: ['natural logarithm', Math.log], log: ['logarithm', Math.log10], exp: ['power of e', Math.exp],
};
/** What it is, what its lower limit is called, and what stands behind it. */
export const BIG_NAMES: Record<string, readonly [string, string, string]> = {
  sum: ['sum of many', 'from', 'what is added up'], prod: ['product of many', 'from', 'what is multiplied'], lim: ['limit', 'as', 'of'],
  int: ['integral', 'from', 'what is added up'], oint: ['integral around', 'along', 'what is added up'], iint: ['double integral', 'over', 'what is added up'],
};
export const isRelation = (s: string) => /^[=<>≤≥≠≈≡→⇒⇔⇌∝~∈⊂]$/.test(s);
export const SIGN: Record<string, string> = { '+': 'plus', '−': 'minus', '±': 'plus or minus', '∓': 'minus or plus', '∪': 'or', '∩': 'and' };
export const TIMES: Record<string, string> = { '·': 'times', '×': 'times', '/': 'divided by', '÷': 'divided by' };

export function factorial(n: number): number {
  if (n < 0 || n > 170 || n % 1 !== 0) return NaN;
  let f = 1;
  for (let k = 2; k <= n; k++) f *= k;
  return f;
}

/** Adds or multiplies step by step; an integral by Simpson's rule. */
export function summed(name: string, along: string, low: Part | undefined, high: Part | undefined, body: Part, given: Given): number[] {
  const step = low?.what === 'equation' ? low.kids : undefined;
  const [a, b] = [(step ? step[1] : low)?.worth(given)[0], high?.worth(given)[0]];
  if (a === undefined || b === undefined) return [];
  const at = (key: string, v: number) => body.worth(new Map(given).set(key, v))[0] ?? NaN;
  if (name.includes('int')) {
    if (along === '') return [];
    const [n, h] = [200, (b - a) / 200];
    let s = at(along, a) + at(along, b);
    for (let k = 1; k < n; k++) s += at(along, a + k * h) * (k % 2 === 1 ? 4 : 2);
    return [(s * h) / 3];
  }
  // ponytail: at most 2000 steps, so a sum to a million costs no time; it then has no value.
  if (step === undefined || b - a > 2000) return [];
  const key = plainSign(step[0].tex);
  let s = name === 'sum' ? 0 : 1;
  for (let v = a; v <= b; v++) s = name === 'sum' ? s + at(key, v) : s * at(key, v);
  return [s];
}
