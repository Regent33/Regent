// One sheet as it is drawn: rows of written cells, and what floats over them.
import { type Cells, type Chart, chartOf } from './chart';
import type { Theme } from './color';
import type { Value } from './numberFormat';
import { type Parts, linked } from './parts';
import { type Raw, type RawSheet, place } from './sheetCells';
import type { CellStyle } from './sheetLook';
import { type XmlNode, at, deep, every, num } from './xml';

const MOST_COLUMNS = 100;

export interface Cell {
  readonly column: number;
  readonly text: string;
  readonly look: number;
  readonly color?: string;
  /** Numbers stand at the right. */ readonly side: 'left' | 'right' | 'center';
  /** Not worked out here: the text is the formula. */ readonly open?: boolean;
}
export interface Row {
  readonly index: number;
  readonly height: number;
  readonly cells: readonly Cell[];
}
export interface Floating {
  readonly row: number;
  readonly column: number;
  readonly dx: number;
  readonly dy: number;
  readonly width: number;
  readonly height: number;
  readonly chart?: Chart;
  readonly picture?: string;
  readonly alt: string;
}
export interface Sheet {
  readonly name: string;
  readonly widths: readonly number[];
  readonly rows: readonly Row[];
  /** `row,column` of a merged area's first cell, and how far it goes. */
  readonly merged: ReadonlyMap<string, { readonly down: number; readonly across: number }>;
  readonly frozen: { readonly rows: number; readonly columns: number };
  readonly lines: boolean;
  readonly floating: readonly Floating[];
  /** There are more rows or columns than are read here. */
  readonly cut: boolean;
}
export function grid(
  name: string,
  { root, rows, heights, last, cut }: RawSheet,
  looks: readonly CellStyle[],
  result: (cell: Raw) => { value: Value; open?: boolean },
  shown: (value: Value, format: string | undefined) => { text: string; color?: string },
): Omit<Sheet, 'floating'> {
  const sheet = at(root, 'worksheet');
  const format = at(sheet, 'sheetFormatPr')?.attrs;
  const [usual, tall] = [num(format?.defaultColWidth, 8.43) * 7 + 5, (num(format?.defaultRowHeight, 15) * 4) / 3];
  let columns = 0;
  const made = Array.from({ length: last + 1 }, (_, index): Row => ({
    index,
    height: heights.get(index) ?? tall,
    cells: [...(rows.get(index) ?? [])]
      .filter(([column]) => column < MOST_COLUMNS)
      .sort(([a], [b]) => a - b)
      .map(([column, cell]): Cell => {
        columns = Math.max(columns, column + 1);
        const { value, open } = result(cell);
        return {
          column,
          look: cell.look,
          side: open || typeof value === 'string' ? 'left' : typeof value === 'boolean' ? 'center' : 'right',
          ...(open ? { text: String(value), open } : value === '' ? { text: '' } : shown(value, looks[cell.look]?.format)),
        };
      }),
  }));
  const widths: number[] = Array.from({ length: Math.min(MOST_COLUMNS, Math.max(columns, 1)) }, () => usual);
  for (const { attrs } of every(at(sheet, 'cols'), 'col'))
    for (let c = num(attrs.min) - 1; c < Math.min(num(attrs.max), widths.length); c++)
      widths[c] = attrs.hidden === '1' ? 0 : num(attrs.width, 8.43) * 7 + 5;
  const pane = at(sheet, 'sheetViews/sheetView/pane')?.attrs;
  const frozen = pane?.state?.startsWith('frozen') ? { rows: num(pane.ySplit), columns: num(pane.xSplit) } : { rows: 0, columns: 0 };
  const merged = new Map(
    every(at(sheet, 'mergeCells'), 'mergeCell').map(({ attrs }) => {
      const [a, b] = (attrs.ref ?? 'A1').split(':').map(place) as [[number, number], [number, number]?];
      return [a.join(','), { down: (b ?? a)[0] - a[0] + 1, across: (b ?? a)[1] - a[1] + 1 }];
    }),
  );
  return {
    name,
    widths,
    rows: made,
    merged,
    frozen,
    lines: at(sheet, 'sheetViews/sheetView')?.attrs.showGridLines !== '0',
    cut: cut || columns >= MOST_COLUMNS,
  };
}

/** The charts and pictures that lie over the cells. */
export async function floatingOn(
  parts: Parts,
  path: string,
  theme: Theme,
  cells: Cells,
  { widths, rows }: Pick<Sheet, 'widths' | 'rows'>,
): Promise<Floating[]> {
  const drawing = await linked(parts, path, 'drawing');
  if (drawing === undefined) return [];
  const links = await parts.links(drawing);
  const anchors = at((await parts.xml(drawing))?.root, 'wsDr')?.kids.filter((kid) => /Anchor$/.test(kid.name)) ?? [];
  const found = await Promise.all(
    anchors.map(async (anchor): Promise<Floating | undefined> => {
      const [from, to, ext] = [at(anchor, 'from'), at(anchor, 'to'), at(anchor, 'ext')?.attrs];
      const value = (node: XmlNode | undefined, name: string) => num(at(node, name)?.text);
      const spot = {
        row: value(from, 'row'),
        column: value(from, 'col'),
        dx: value(from, 'colOff') / 9525,
        dy: value(from, 'rowOff') / 9525,
        alt: deep(anchor, 'cNvPr')[0]?.attrs.descr ?? '',
      };
      // From one cell to another, or so many px. Cells beyond the used ones have Excel's usual size.
      const between = (a: number, b: number, one: (i: number) => number) =>
        Array.from({ length: Math.min(500, Math.max(0, b - a)) }, (_, i) => one(a + i)).reduce((sum, n) => sum + n, 0);
      const size =
        ext === undefined
          ? {
              width: between(spot.column, value(to, 'col'), (c) => widths[c] ?? 64) + value(to, 'colOff') / 9525 - spot.dx,
              height: between(spot.row, value(to, 'row'), (r) => rows[r]?.height ?? 20) + value(to, 'rowOff') / 9525 - spot.dy,
            }
          : { width: num(ext.cx) / 9525, height: num(ext.cy) / 9525 };
      const [chart, picture] = [
        links[deep(anchor, 'chart')[0]?.attrs['r:id'] ?? ''],
        links[deep(anchor, 'blip')[0]?.attrs['r:embed'] ?? ''],
      ];
      if (chart !== undefined) {
        const drawn = chartOf((await parts.xml(chart.target))?.root, theme, cells);
        return drawn && { ...spot, ...size, chart: drawn };
      }
      const url = picture === undefined ? undefined : parts.picture(picture.target);
      return url === undefined ? undefined : { ...spot, ...size, picture: url };
    }),
  );
  return found.filter((one) => one !== undefined);
}
