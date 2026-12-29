// Fractions as parts of a whole, checked: "3/4 is bigger than 2/3" or
// "1/4 + 2/4 = 3/4", as bars or circles (print/maths draws them).
import { capStr } from './presentCoerce';

export type Fraction = { num: number; den: number; label?: string };
export type FractionSpec = {
  type: 'fraction';
  title: string;
  fractions: Fraction[];
  /** Between fractions: "+", "−", "×", "÷", "=", "<", ">", "vs". */
  ops: string[];
  shape: 'bar' | 'circle';
};

const CAP = { fractions: 4, den: 24, wholes: 3 } as const;
const OPS = new Set(['+', '-', '−', '×', 'x', '÷', '/', '=', '<', '>', 'vs']);

/** "3/4", {num:3, den:4} or [3, 4]. */
function fraction(v: unknown): Fraction | null {
  const o = (v ?? {}) as Record<string, unknown>;
  const [n, d] =
    typeof v === 'string'
      ? v.split('/').map((x) => Number(x.trim()))
      : Array.isArray(v)
        ? [Number(v[0]), Number(v[1])]
        : [Number(o.num ?? o.numerator), Number(o.den ?? o.denominator)];
  if (!Number.isInteger(n) || !Number.isInteger(d) || d < 1 || d > CAP.den || n < 0 || n > d * CAP.wholes) return null;
  const label = typeof v === 'object' && v !== null ? capStr(o.label, 40) : null;
  return { num: n, den: d, ...(label ? { label } : {}) };
}

export function validateFraction(o: Record<string, unknown>, title: string): FractionSpec | null {
  const raw = Array.isArray(o.fractions ?? o.items) ? ((o.fractions ?? o.items) as unknown[]) : [];
  const fractions = raw.slice(0, CAP.fractions).map(fraction);
  if (fractions.length === 0 || fractions.some((f) => f === null)) return null;
  const ops = (Array.isArray(o.ops ?? o.operators) ? ((o.ops ?? o.operators) as unknown[]) : [])
    .map((x) => (typeof x === 'string' ? x.trim() : ''))
    .slice(0, fractions.length - 1);
  const shape = o.shape === 'circle' || o.shape === 'pie' ? 'circle' : 'bar';
  return { type: 'fraction', title, fractions: fractions as Fraction[], ops: ops.map((x) => (OPS.has(x) ? x : '')), shape };
}
