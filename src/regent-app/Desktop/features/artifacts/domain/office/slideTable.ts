// A table on a slide. PowerPoint's usual table look (a filled head and light
// bands) is only named in the file, so it is put together here.
import { type Paint, type Theme, fillOf, relight } from './color';
import { type Body, bodyOf } from './slideText';
import { type XmlNode, at, every, num } from './xml';

export interface SlideCell {
  readonly across: number;
  readonly down: number;
  readonly body?: Body;
  readonly css: Readonly<Record<string, string>>;
}
export interface SlideTable {
  readonly widths: readonly number[];
  readonly rows: readonly { readonly height: number; readonly cells: readonly SlideCell[] }[];
}

const PLAIN = new Set(['{2D5ABB26-0587-4C30-8999-92F81FD0307C}', '{5940675A-B579-460E-94D1-54222C63F5DA}']);
const SIDES = { lnL: 'borderLeft', lnR: 'borderRight', lnT: 'borderTop', lnB: 'borderBottom' } as const;

const look = (color: string, bold: boolean): XmlNode => ({
  name: 'defRPr',
  attrs: bold ? { b: '1' } : {},
  text: '',
  kids: [{ name: 'solidFill', attrs: {}, text: '', kids: [{ name: 'srgbClr', attrs: { val: color }, text: '', kids: [] }] }],
});
const band = (theme: Theme, light: number) => `#${relight(theme.accent1!, (l) => l + (1 - l) * light)}`;

export function slideTable(node: XmlNode, paint: Paint, styles: readonly (XmlNode | undefined)[]): SlideTable {
  const says = at(node, 'tblPr');
  const styleId = at(says, 'tableStyleId')?.text;
  const styled = styleId !== undefined && !PLAIN.has(styleId);
  const [head, bands] = [says?.attrs.firstRow === '1', says?.attrs.bandRow === '1'];
  const rows = every(node, 'tr').map((row, r) => ({
    height: num(row.attrs.h) / 9525,
    cells: every(row, 'tc').flatMap((cell): SlideCell[] => {
      if (cell.attrs.hMerge === '1' || cell.attrs.vMerge === '1') return [];
      const tcPr = at(cell, 'tcPr');
      const top = styled && head && r === 0;
      const usual = !styled
        ? undefined
        : top
          ? `#${paint.theme.accent1}`
          : band(paint.theme, bands && (r - (head ? 1 : 0)) % 2 === 0 ? 0.8 : 0.9);
      const fill = fillOf(tcPr, paint) ?? usual;
      const lines = Object.entries(SIDES).flatMap(([name, side]) => {
        const line = at(tcPr, name);
        const color = fillOf(line, paint);
        return color?.startsWith('#')
          ? [[side, `${Math.max(1, num(line?.attrs.w, 12_700) / 9525)}px solid ${color}`]]
          : styled && color === undefined
            ? [[side, '1px solid #FFFFFF']]
            : [];
      });
      const anchor = { ctr: 'middle', b: 'bottom' }[tcPr?.attrs.anchor ?? ''] ?? 'top';
      const room = (name: string, otherwise: number) => num(tcPr?.attrs[name], otherwise) / 9525;
      const body = bodyOf(
        at(cell, 'txBody'),
        styles,
        [],
        paint,
        styled ? look(top ? 'FFFFFF' : (paint.theme[paint.names.tx1 ?? 'dk1'] ?? '000000'), top) : undefined,
      );
      return [
        {
          across: Math.min(200, num(cell.attrs.gridSpan, 1)),
          down: Math.min(1000, num(cell.attrs.rowSpan, 1)),
          ...(body === undefined ? {} : { body }),
          css: {
            ...(fill === undefined || fill === 'none' ? {} : { background: fill }),
            ...Object.fromEntries(lines),
            verticalAlign: anchor,
            padding: `${room('marT', 45_720)}px ${room('marR', 91_440)}px ${room('marB', 45_720)}px ${room('marL', 91_440)}px`,
          },
        },
      ];
    }),
  }));
  return { widths: every(at(node, 'tblGrid'), 'gridCol').map((column) => num(column.attrs.w) / 9525), rows };
}
