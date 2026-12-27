// The cells of an Excel sheet as the file has them, and their results where the
// file has none.
import { type Area, type Look, Failed, columnNumber, workOut } from './formula';
import type { Value } from './numberFormat';
import { type XmlNode, at, deep, every, num } from './xml';

const MOST_ROWS = 50_000;
/** How many cells all formulas of a sheet may look at together, so that no file holds the window up. */
const MOST_LOOKS = 5_000_000;

export interface Raw {
  readonly value?: Value;
  readonly formula?: string;
  readonly look: number;
  done?: { value: Value; open?: boolean };
}
export interface RawSheet {
  readonly root: XmlNode | undefined;
  readonly path: string;
  readonly cut: boolean;
  readonly rows: Map<number, Map<number, Raw>>;
  readonly heights: Map<number, number>;
  readonly last: number;
}

/** `B7` as row 6, column 1. */
export const place = (ref: string): [number, number] => {
  const [, letters = 'A', digits = '1'] = /^\$?([A-Z]+)\$?(\d+)/i.exec(ref) ?? [];
  return [Number(digits) - 1, columnNumber(letters)];
};
export const words = (node: XmlNode | undefined): string =>
  deep(node, 't')
    .map((t) => t.text)
    .join('')
    .replace(/_x([0-9A-F]{4})_/g, (_, code: string) => String.fromCharCode(Number.parseInt(code, 16)));

/** What the file says is in the cell; `t` is its kind. */
function valueOf(cell: XmlNode, shared: readonly string[]): Value | undefined {
  if (cell.attrs.t === 'inlineStr') return words(at(cell, 'is'));
  const said = at(cell, 'v')?.text;
  if (said === undefined) return undefined;
  if (cell.attrs.t === 's') return shared[num(said)];
  if (cell.attrs.t === 'b') return said === '1';
  return ['str', 'e', 'd'].includes(cell.attrs.t ?? '') ? said : num(said);
}

export function rawRows(root: XmlNode | undefined, shared: readonly string[]): Pick<RawSheet, 'rows' | 'heights' | 'last' | 'cut'> {
  const [rows, heights] = [new Map<number, Map<number, Raw>>(), new Map<number, number>()];
  let [last, cut] = [-1, false];
  for (const row of every(at(root, 'worksheet/sheetData'), 'row')) {
    const r = num(row.attrs.r, last + 2) - 1;
    if (!(r >= 0 && r < MOST_ROWS)) {
      cut = true;
      continue;
    }
    last = Math.max(last, r);
    if (row.attrs.hidden === '1') heights.set(r, 0);
    else if (row.attrs.ht !== undefined) heights.set(r, (num(row.attrs.ht) * 4) / 3);
    const cells = new Map<number, Raw>();
    let column = -1;
    for (const cell of every(row, 'c')) {
      column = cell.attrs.r === undefined ? column + 1 : place(cell.attrs.r)[1];
      const formula = at(cell, 'f')?.text;
      const value = valueOf(cell, shared);
      cells.set(column, { look: num(cell.attrs.s), ...(value === undefined ? {} : { value }), ...(formula ? { formula } : {}) });
    }
    rows.set(r, cells);
  }
  return { rows, heights, last, cut };
}

/** Works out the cells of the sheets in `open`, but only where the file leaves that to
 * Excel (`unfinished`); a result that is in the file is taken as it is. */
export function calculator(open: ReadonlyMap<string, RawSheet>, unfinished: boolean) {
  const busy = new Set<Raw>();
  let looks = MOST_LOOKS;
  const result = (sheet: string, cell: Raw): { value: Value; open?: boolean } => {
    if (cell.formula === undefined || !unfinished) return { value: cell.value ?? '' };
    if (cell.done !== undefined) return cell.done;
    if (busy.has(cell)) return { value: 0 };
    busy.add(cell);
    try {
      cell.done = { value: workOut(cell.formula, look(sheet)) };
    } catch (e) {
      cell.done = e instanceof Failed ? { value: e.message } : { value: `=${cell.formula}`, open: true };
    }
    busy.delete(cell);
    return cell.done;
  };
  const look =
    (own: string): Look =>
    ({ sheet = own, row, column, rows, columns }: Area) => {
      const from = open.get(sheet);
      if (from === undefined) throw new Error(`no sheet ${sheet}`);
      const end = Math.min(row + rows, from.last + 1);
      looks -= Math.max(1, end - row) * columns;
      if (looks < 0) throw new Error('too much to work out here');
      return Array.from({ length: Math.max(rows === 1 ? 1 : 0, end - row) }, (_, r) =>
        Array.from({ length: columns }, (_, c) => {
          const cell = from.rows.get(row + r)?.get(column + c);
          if (cell === undefined || (cell.value === undefined && cell.formula === undefined)) return undefined;
          const got = result(sheet, cell);
          if (got.open) throw new Error('needs a cell that is not worked out');
          return got.value;
        }),
      );
    };
  return { result, look };
}
