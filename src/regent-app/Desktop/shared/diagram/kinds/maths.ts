// Maths: what a model writes for formulas, graphs, vectors, matrices, chance
// and the first steps with numbers.
import { branch, flag, list, maybe, number, or, range, type Reader, shape, table, text, when } from '../read';
import { formula } from '../space/formula';

/** A formula of x that can be read. */
const curve: Reader<string> = when(text(120), (y) => formula(y.replace(/^\s*(?:y|f\(x\))\s*=/, '')) !== undefined);
const cell = text(12);

/** What the letters of a formula mean. */
const letters = or(list(shape({ symbol: text(24), means: text(70) }, { means: ['meaning', 'label'] }), 10), []);

export const MATHS = {
  formula: shape({ lines: list(text(160), 5), parts: letters }, { lines: ['tex', 'steps', 'formula'] }),
  breakdown: shape({ formula: text(240), values: or(table(number(), 16), {}), parts: letters }, { formula: ['tex', 'expression', 'lines'], values: ['given', 'numbers'] }),
  matrix: shape({ matrices: list(list(list(cell, 6), 6), 4), ops: or(list(text(3), 3), []), names: or(list(text(16), 4), []) }),
  plot: shape({ curves: list(shape({ y: curve, name: maybe(text(30)) }, { y: ['f', 'formula'] }), 4), x: or<[number, number]>(range(), [-5, 5]), y: maybe(range()), marks: or(list(shape({ x: number(), y: maybe(number()), label: or(text(30), '') }), 6), []) }, { curves: ['functions'] }),
  integral: shape({ y: curve, from: number(-1e4, 1e4), to: number(-1e4, 1e4), x: maybe(range()) }, { y: ['f', 'formula'] }),
  unitcircle: shape({ angle: number(-720, 720) }, { angle: ['degrees'] }),
  vectors: shape({ vectors: list(shape({ x: number(-1e6, 1e6), y: number(-1e6, 1e6), name: or(text(16), '') }), 4), sum: or(flag, false) }),
  placevalue: shape({ number: number(0, 9999) }, { number: ['value'] }),
  times: shape({ rows: number(1, 12), columns: number(1, 20) }),
  chances: branch(4, 24),
  bell: shape({ mean: number(), sd: number(1e-9), from: maybe(number()), to: maybe(number()), unit: or(text(16), '') }),
  boxplot: shape({ boxes: list(shape({ values: list(number(), 200, 5), name: or(text(24), '') }), 5), unit: or(text(16), '') }),
  histogram: shape({ values: list(number(), 400, 5), bins: maybe(number(3, 20)), unit: or(text(24), '') }),
  scatter: shape({ points: list(shape({ x: number(), y: number(), label: maybe(text(24)) }), 60, 2), x: or(text(30), ''), y: or(text(30), ''), trend: or(flag, false) }),
  polygon: shape({ sides: number(3, 12), name: maybe(text(30)) }),
};
