// Works out the common formulas of a sheet. A workbook that Regent wrote holds
// no results (Excel fills them in when it opens the file), so without this
// every total would read 0. What it can't work out it says, by throwing `Unknown`.
import { type Step, Failed, FUNCTIONS, LAZY, compare, number, one, text } from './formulaFunctions';
import type { Value } from './numberFormat';

export { Failed };

export class Unknown extends Error {}
export interface Area {
  readonly sheet?: string;
  readonly row: number;
  readonly column: number;
  readonly rows: number;
  readonly columns: number;
}
/** The values of an area, row by row; an empty cell is undefined. */
export type Look = (area: Area) => (Value | undefined)[][];

const TOKEN =
  /\s*(?:(\d+\.?\d*(?:e[+-]?\d+)?|\.\d+)|"((?:[^"]|"")*)"|((?:'(?:[^']|'')+'|[\p{L}_][\p{L}\d_.]*)!)?\$?([a-z]{1,3})(?:\$?(\d+)(?::\$?([a-z]{1,3})\$?(\d+))?|:\$?([a-z]{1,3}))(?![\w(])|([a-z_][\w.]*)\s*(\()?|(<=|>=|<>|[-+*/^&=<>(),%;]))/iuy;

export const columnNumber = (letters: string): number => [...letters.toUpperCase()].reduce((n, c) => n * 26 + c.charCodeAt(0) - 64, 0) - 1;

const POWER: Record<string, number> = { '=': 1, '<>': 1, '<': 1, '>': 1, '<=': 1, '>=': 1, '&': 2, '+': 3, '-': 3, '*': 4, '/': 4, '^': 6 };

/** The value of a formula, as the file writes it: without the `=`, with commas between arguments. */
export function workOut(formula: string, look: Look): Value {
  const tokens: RegExpExecArray[] = [];
  TOKEN.lastIndex = 0;
  for (let from = 0; from < formula.trimEnd().length; from = TOKEN.lastIndex) {
    const token = TOKEN.exec(formula);
    if (token === null) throw new Unknown(formula);
    tokens.push(token);
  }
  let i = 0;
  const sign = () => tokens[i]?.[11];
  const take = (wanted: string) => {
    if (sign() !== wanted) throw new Unknown(formula);
    i++;
  };

  function first(): Step {
    const token = tokens[i++];
    if (token === undefined) throw new Unknown(formula);
    const [, digits, quoted, sheet, c1, r1, c2, r2, wholeColumn, name, open, operator] = token;
    if (digits !== undefined) return () => Number(digits);
    if (quoted !== undefined) return () => quoted.replace(/""/g, '"');
    if (c1 !== undefined) {
      const [from, to] = [columnNumber(c1), columnNumber(c2 ?? wholeColumn ?? c1)];
      const [top, end] = wholeColumn === undefined ? [Number(r1) - 1, Number(r2 ?? r1) - 1] : [0, Infinity];
      const area = {
        row: Math.min(top, end),
        column: Math.min(from, to),
        rows: Math.abs(end - top) + 1,
        columns: Math.abs(to - from) + 1,
        ...(sheet === undefined ? {} : { sheet: sheet.slice(0, -1).replace(/^'|'$/g, '').replace(/''/g, "'") }),
      };
      return () => (c2 === undefined && wholeColumn === undefined ? look(area)[0]?.[0] : look(area));
    }
    if (name !== undefined) {
      const known = name.toUpperCase().replace(/^_XLFN\./, '');
      if (open === undefined) {
        if (known === 'TRUE' || known === 'FALSE') return () => known === 'TRUE';
        throw new Unknown(name);
      }
      const args: Step[] = [];
      while (sign() !== ')') {
        args.push(sign() === ',' ? () => undefined : after(0));
        if (sign() === ',') i++;
        else break;
      }
      take(')');
      const [lazy, eager] = [LAZY[known], FUNCTIONS[known]];
      if (lazy === undefined && eager === undefined) throw new Unknown(name);
      return lazy === undefined ? () => eager!(args.map((step) => step())) : () => lazy(args);
    }
    if (operator === '(') {
      const inner = after(0);
      take(')');
      return inner;
    }
    if (operator === '-' || operator === '+') {
      const inner = after(6);
      return operator === '-' ? () => -number(inner()) : inner;
    }
    throw new Unknown(formula);
  }

  function after(least: number): Step {
    let left = first();
    for (;;) {
      const operator = sign();
      const [a, power] = [left, POWER[operator ?? '']];
      if (operator === '%') {
        i++;
        left = () => number(a()) / 100;
        continue;
      }
      if (operator === undefined || power === undefined || power <= least) return left;
      i++;
      const b = after(power);
      left =
        operator === '&'
          ? () => text(a()) + text(b())
          : power === 1
            ? () => compare(one(a()), operator, one(b()))
            : () => {
                const [x, y] = [number(a()), number(b())];
                if (operator === '/' && y === 0) throw new Failed('#DIV/0!');
                return operator === '+' ? x + y : operator === '-' ? x - y : operator === '*' ? x * y : operator === '/' ? x / y : x ** y;
              };
    }
  }

  const step = after(0);
  if (i < tokens.length) throw new Unknown(formula);
  return one(step()) ?? 0;
}
