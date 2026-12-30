// A tiny reader for formulas of x and y, such as "sin(x) * cos(y)". It knows
// numbers, + - * / ^, brackets and a handful of functions, and nothing else, so
// a model's text is never run as code.

const CALLS: Record<string, (v: number) => number> = {
  sin: Math.sin,
  cos: Math.cos,
  tan: Math.tan,
  exp: Math.exp,
  sqrt: (v) => Math.sqrt(Math.max(0, v)),
  abs: Math.abs,
  ln: (v) => Math.log(Math.max(1e-9, v)),
};

type Fn = (x: number, y: number) => number;

export function formula(text: string): Fn | undefined {
  const parts =
    text
      .replace(/−/g, '-')
      .replace(/²/g, '^2')
      .replace(/³/g, '^3')
      .match(/\d+(?:\.\d+)?|[a-z]+|[-+*/^()]|\S/gi) ?? [];
  if (parts.length === 0 || parts.length > 80) return undefined;
  let i = 0;
  const fail = () => {
    throw new Error('not a formula');
  };
  const sum = (): Fn => {
    let a = product();
    while (parts[i] === '+' || parts[i] === '-') {
      const [op, l, r] = [parts[i++], a, product()];
      a = op === '+' ? (x, y) => l(x, y) + r(x, y) : (x, y) => l(x, y) - r(x, y);
    }
    return a;
  };
  const product = (): Fn => {
    let a = sign();
    for (;;) {
      const next = parts[i];
      if (next === '*' || next === '/') {
        i++;
        const [l, r] = [a, sign()];
        a = next === '*' ? (x, y) => l(x, y) * r(x, y) : (x, y) => l(x, y) / (r(x, y) || 1e-9);
      } else if (next !== undefined && /^[a-z0-9(]/i.test(next)) {
        const [l, r] = [a, power()];
        a = (x, y) => l(x, y) * r(x, y);
      } // 2x
      else return a;
    }
  };
  const sign = (): Fn => {
    if (parts[i] === '-') {
      i++;
      const a = sign();
      return (x, y) => -a(x, y);
    }
    return power();
  };
  const power = (): Fn => {
    const a = atom();
    if (parts[i] !== '^') return a;
    i++;
    const b = sign();
    return (x, y) => a(x, y) ** b(x, y);
  };
  const atom = (): Fn => {
    const p = parts[i++];
    if (p === undefined) return fail();
    if (/^\d/.test(p)) {
      const v = Number(p);
      return () => v;
    }
    if (p === '(') {
      const a = sum();
      if (parts[i++] !== ')') fail();
      return a;
    }
    const name = p.toLowerCase();
    if (name === 'x') return (x) => x;
    if (name === 'y') return (_, y) => y;
    if (name === 'pi') return () => Math.PI;
    if (name === 'e') return () => Math.E;
    const call = Object.hasOwn(CALLS, name) ? CALLS[name] : undefined;
    if (call === undefined || parts[i++] !== '(') return fail();
    const a = sum();
    if (parts[i++] !== ')') fail();
    return (x, y) => call(a(x, y));
  };
  try {
    const all = sum();
    return i === parts.length ? all : undefined;
  } catch {
    return undefined;
  }
}
