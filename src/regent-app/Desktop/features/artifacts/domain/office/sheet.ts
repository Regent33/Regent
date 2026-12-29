// An Excel file as grids to draw: the first rows of each sheet, in the cells'
// own looks, with results worked out where the file holds none.
import type { Cells } from './chart';
import { type Theme, themeOf } from './color';
import { shownAs } from './numberFormat';
import { type Parts, linked } from './parts';
import { type RawSheet, calculator, place, rawRows, words } from './sheetCells';
import { type Sheet, floatingOn, grid } from './sheetGrid';
import { type CellStyle, looksOf } from './sheetLook';
import { at, every } from './xml';

export interface Workbook {
  readonly names: readonly string[];
  readonly looks: readonly CellStyle[];
  sheet(i: number): Promise<Sheet>;
}

export async function readWorkbook(parts: Parts, lang = 'en'): Promise<Workbook> {
  const main = (await linked(parts, '', 'officeDocument')) ?? 'xl/workbook.xml';
  const book = at((await parts.xml(main))?.root, 'workbook');
  if (book === undefined) throw new Error('no workbook in this file');
  const part = async (type: string, until?: string) => {
    const path = await linked(parts, main, type);
    return path === undefined ? undefined : (await parts.xml(path, until))?.root;
  };
  const theme: Theme = themeOf(await part('theme'));
  const looks = looksOf(await part('styles'), theme);
  const shared = every(at(await part('sharedStrings', '</si>'), 'sst'), 'si').map(words);
  const links = await parts.links(main);
  const sheets = every(at(book, 'sheets'), 'sheet')
    .filter((s) => s.attrs.state === undefined || s.attrs.state === 'visible')
    .flatMap((s) => {
      const link = links[s.attrs['r:id'] ?? ''];
      return link?.type === 'worksheet' ? [{ name: s.attrs.name ?? '', path: link.target }] : [];
    });
  const from1904 = at(book, 'workbookPr')?.attrs.date1904 === '1';
  /** Written by a library, not by Excel: it leaves the results for Excel to fill in. */
  const unfinished = at(book, 'calcPr')?.attrs.fullCalcOnLoad === '1';

  const raws = new Map<string, Promise<RawSheet>>();
  const raw = (path: string) => {
    const known =
      raws.get(path) ??
      parts.xml(path, '</row>').then((part): RawSheet => {
        const read = rawRows(part?.root, shared);
        return { root: part?.root, path, ...read, cut: read.cut || (part?.cut ?? false) };
      });
    raws.set(path, known);
    return known;
  };

  return {
    names: sheets.map((s) => s.name),
    looks,
    async sheet(i) {
      const { name, path } = sheets[i]!;
      const own = await raw(path);
      // A formula may ask any other sheet.
      const open = new Map([[name, own]]);
      if (unfinished) for (const other of sheets) open.set(other.name, await raw(other.path));
      const { result } = calculator(open, unfinished);
      const { look } = calculator(open, unfinished);
      const cells: Cells = (ref) => {
        const [, sheet, area] = /^(?:(.+)!)?([^!]+)$/.exec(ref) ?? [];
        const [a, b = a] = (area ?? 'A1').split(':').map(place) as [[number, number], [number, number]?];
        const from = (sheet ?? name).replace(/^'|'$/g, '').replace(/''/g, "'");
        try {
          const values = look(name)({ sheet: from, row: a[0], column: a[1], rows: b[0] - a[0] + 1, columns: b[1] - a[1] + 1 });
          return values.flat().map((v) => (typeof v === 'boolean' ? String(v) : v));
        } catch {
          // Another file's cells, or too many: the chart has a copy of its own.
          return undefined;
        }
      };
      const drawn = grid(
        name,
        own,
        looks,
        (cell) => result(name, cell),
        (v, format) => shownAs(v, format, lang, from1904),
      );
      return { ...drawn, floating: await floatingOn(parts, path, theme, cells, drawn) };
    },
  };
}
