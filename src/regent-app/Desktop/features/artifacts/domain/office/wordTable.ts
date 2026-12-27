// A table of a Word file: which cells run across or down, and the look each gets
// from the table's style, the table itself and its own say.
import type { Block, Reader } from './word';
import { type CellLook, type Edges, type RunLook, cellLook, over, px } from './wordLook';
import { type XmlNode, at, every, num } from './xml';

export interface Cell {
  readonly across: number;
  down: number;
  readonly look: CellLook;
  readonly blocks: readonly Block[];
}
export interface Table {
  readonly kind: 'table';
  readonly widths: readonly number[];
  readonly left: number;
  readonly align?: string;
  readonly rows: readonly (readonly Cell[])[];
}

/** Word itself allows 63. */
const MOST_COLUMNS = 100;

/** The bits of the old way to say which parts of a table style count. */
const BITS = { firstRow: 0x20, lastRow: 0x40, firstColumn: 0x80, lastColumn: 0x100, noHBand: 0x200 } as const;

/** The sides of one cell of the grid: the table's own at its rim, its inner lines between cells. */
function sides(all: Edges = {}, top: boolean, bottom: boolean, left: boolean, right: boolean): Edges {
  const pick = (rim: boolean, side: keyof Edges, inner: keyof Edges) => (rim ? all[side] : (all[inner] ?? undefined));
  return Object.fromEntries(
    Object.entries({
      top: pick(top, 'top', 'insideH'),
      bottom: pick(bottom, 'bottom', 'insideH'),
      left: pick(left, 'left', 'insideV'),
      right: pick(right, 'right', 'insideV'),
    }).filter(([, line]) => line !== undefined),
  );
}

export function tableOf(node: XmlNode, reader: Reader): Table {
  const tblPr = at(node, 'tblPr');
  const style = reader.styles.table(at(tblPr, 'tblStyle')?.attrs.val);
  const all = over(style.cell, cellLook(tblPr));
  const says = at(tblPr, 'tblLook')?.attrs ?? {};
  const has = (name: keyof typeof BITS) =>
    says[name] === undefined ? (Number.parseInt(says.val ?? '0', 16) & BITS[name]) !== 0 : /^(1|true|on)$/.test(says[name]!);
  const widths = every(at(node, 'tblGrid'), 'gridCol').map((column) => px(column.attrs.w));
  const rows = node.kids.flatMap((kid) => (kid.name === 'tr' ? [kid] : kid.name === 'sdt' ? every(at(kid, 'sdtContent'), 'tr') : []));
  /** The cell that a column's cells below may belong to. */
  const above: (Cell | undefined)[] = [];
  const made = rows.map((row, r) => {
    let column = Math.min(MOST_COLUMNS, num(at(row, 'trPr/gridBefore')?.attrs.val));
    const cells = row.kids.flatMap((kid) => (kid.name === 'tc' ? [kid] : kid.name === 'sdt' ? every(at(kid, 'sdtContent'), 'tc') : []));
    return cells.flatMap((cell, c): Cell[] => {
      const tcPr = at(cell, 'tcPr');
      const across = Math.min(MOST_COLUMNS, Math.max(1, num(at(tcPr, 'gridSpan')?.attrs.val, 1)));
      const from = column;
      column += across;
      const merge = at(tcPr, 'vMerge');
      if (merge !== undefined && merge.attrs.val !== 'restart') {
        const owner = above[from];
        if (owner !== undefined) owner.down += 1;
        return [];
      }
      const head = has('firstRow') && r === 0;
      const kinds = [
        ...(has('noHBand') || head ? [] : [(r - (has('firstRow') ? 1 : 0)) % 2 === 0 ? 'band1Horz' : 'band2Horz']),
        ...(has('firstColumn') && c === 0 ? ['firstCol'] : []),
        ...(has('lastColumn') && c === cells.length - 1 ? ['lastCol'] : []),
        ...(has('lastRow') && r === rows.length - 1 ? ['lastRow'] : []),
        ...(head ? ['firstRow'] : []),
      ].flatMap((name) => style.parts[name] ?? []);
      const rim = [r === 0, r === rows.length - 1, from === 0, column >= widths.length] as const;
      let look: CellLook = { ...all, edges: sides(all.edges, ...rim) };
      let run: RunLook = style.run;
      for (const part of kinds) {
        look = over(look, part.cell);
        run = { ...run, ...part.run };
      }
      const one: Cell = { across, down: 1, look: over(look, cellLook(tcPr)), blocks: reader.blocks(cell, { run, para: style.para }) };
      for (let i = from; i < column; i++) above[i] = merge === undefined ? undefined : one;
      return [one];
    });
  });
  const align = at(tblPr, 'jc')?.attrs.val;
  return { kind: 'table', widths, left: px(at(tblPr, 'tblInd')?.attrs.w), rows: made, ...(align === undefined ? {} : { align }) };
}
