// Round steps for the axis of a chart, and its numbers written short.
export interface Scale {
  readonly low: number;
  readonly high: number;
  readonly steps: readonly number[];
}

/** From zero, or from below it, to just over the biggest: `0, 20, 40, 60`. */
export function scaleFor(values: readonly number[], about = 5): Scale {
  const [low, high] = [Math.min(0, ...values), Math.max(0, ...values)];
  const rough = (high - low || 1) / about;
  const ten = 10 ** Math.floor(Math.log10(rough));
  const step = [1, 2, 2.5, 5, 10].map((n) => n * ten).find((n) => n >= rough * 0.999)!;
  const [from, to] = [Math.floor(low / step + 1e-9), Math.max(1, Math.ceil(high / step - 1e-9))];
  return {
    low: from * step,
    high: to * step,
    steps: Array.from({ length: to - from + 1 }, (_, i) => Number(((from + i) * step).toPrecision(12))),
  };
}

export const short = (n: number): string => {
  const [by, sign] = Math.abs(n) >= 1e9 ? [1e9, 'B'] : Math.abs(n) >= 1e6 ? [1e6, 'M'] : [1, ''];
  return `${(n / by).toLocaleString('en', { maximumFractionDigits: 2 })}${sign}`;
};
