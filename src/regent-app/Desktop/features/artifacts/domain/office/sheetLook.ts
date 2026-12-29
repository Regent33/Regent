// The looks of an Excel file's cells: each cell names one by number, and it is
// put together from lists of fonts, fills, borders and number formats.
import { type Theme, isHex, tinted } from './color';
import { BUILT_IN } from './numberFormat';
import { type XmlNode, at, every, isOn, num } from './xml';

/** As CSS, plus the number format. */
export interface CellStyle {
  readonly css: Readonly<Record<string, string | number>>;
  readonly format: string;
  /** Says itself on which side the words stand. */
  readonly sided: boolean;
  readonly wraps: boolean;
}

/** Excel's old numbered colours, from the ninth on: eight at a time. */
const INDEXED = (
  '000000FFFFFFFF000000FF000000FFFFFF00FF00FF00FFFF' +
  '800000008000000080808000800080008080C0C0C0808080' +
  '9999FF993366FFFFCCCCFFFF660066FF80800066CCCCCCFF' +
  '000080FF00FFFFFF0000FFFF8000808000000080800000FF' +
  '00CCFFCCFFFFCCFFCCFFFF9999CCFFFF99CCCC99FFFFCC99' +
  '3366FF33CCCC99CC00FFCC00FF9900FF6600666699969696' +
  '003366339966003300333300993300993366333399333333'
).match(/.{6}/g)!;
/** The order in which a cell counts the theme's colours: light and dark change places. */
const THEME = ['lt1', 'dk1', 'lt2', 'dk2', 'accent1', 'accent2', 'accent3', 'accent4', 'accent5', 'accent6', 'hlink', 'folHlink'];
const LINES: Record<string, string> = {
  thin: '1px solid',
  hair: '1px dotted',
  dotted: '1px dotted',
  dashed: '1px dashed',
  medium: '2px solid',
  mediumDashed: '2px dashed',
  thick: '3px solid',
  double: '3px double',
};

function colorOf(node: XmlNode | undefined, theme: Theme): string | undefined {
  if (node === undefined) return undefined;
  const { rgb, theme: named, indexed, tint } = node.attrs;
  const own =
    rgb !== undefined
      ? rgb.slice(-6)
      : named !== undefined
        ? theme[THEME[num(named)] ?? '']
        : INDEXED[num(indexed, 64) - (num(indexed, 64) < 8 ? 0 : 8)];
  return isHex(own) ? `#${tinted(own, num(tint))}` : undefined;
}

export function looksOf(root: XmlNode | undefined, theme: Theme): CellStyle[] {
  const sheet = at(root, 'styleSheet');
  const list = (name: string, item: string) => every(at(sheet, name), item);
  const formats = new Map(list('numFmts', 'numFmt').map((f) => [f.attrs.numFmtId ?? '', f.attrs.formatCode ?? 'General']));
  const fonts = list('fonts', 'font').map((font, i, all) => {
    const [size, normal, name, color] = [
      num(at(font, 'sz')?.attrs.val, 11),
      num(at(all[0], 'sz')?.attrs.val, 11),
      at(font, 'name')?.attrs.val,
      colorOf(at(font, 'color'), theme),
    ];
    const lines = [isOn(at(font, 'u')) && 'underline', isOn(at(font, 'strike')) && 'line-through'].filter(Boolean).join(' ');
    return {
      ...(isOn(at(font, 'b')) ? { fontWeight: 700 } : {}),
      ...(isOn(at(font, 'i')) ? { fontStyle: 'italic' } : {}),
      ...(lines === '' ? {} : { textDecoration: lines }),
      ...(color === undefined ? {} : { color }),
      ...(size === normal && i === 0 ? {} : { fontSize: `${(size * 4) / 3}px` }),
      ...(name === undefined ? {} : { fontFamily: `"${name.replace(/["\\]/g, '')}", Calibri, sans-serif` }),
    };
  });
  const fills = list('fills', 'fill').map((fill): Record<string, string> => {
    const pattern = at(fill, 'patternFill');
    if (pattern === undefined || ['none', undefined].includes(pattern.attrs.patternType)) return {};
    const color =
      colorOf(at(pattern, 'fgColor'), theme) ??
      (pattern.attrs.patternType === 'gray125' ? undefined : colorOf(at(pattern, 'bgColor'), theme));
    return color === undefined ? {} : { backgroundColor: color };
  });
  const borders = list('borders', 'border').map((border) =>
    Object.fromEntries(
      ['Left', 'Right', 'Top', 'Bottom'].flatMap((side) => {
        const line = at(border, side.toLowerCase());
        const kind = LINES[line?.attrs.style ?? ''];
        return kind === undefined ? [] : [[`border${side}`, `${kind} ${colorOf(at(line, 'color'), theme) ?? '#000000'}`]];
      }),
    ),
  );
  return list('cellXfs', 'xf').map((xf) => {
    const place = at(xf, 'alignment')?.attrs ?? {};
    const side = { center: 'center', centerContinuous: 'center', right: 'right', left: 'left', justify: 'justify' }[place.horizontal ?? ''];
    const id = xf.attrs.numFmtId ?? '0';
    return {
      css: {
        ...fonts[num(xf.attrs.fontId)],
        ...fills[num(xf.attrs.fillId)],
        ...borders[num(xf.attrs.borderId)],
        ...(side === undefined ? {} : { textAlign: side }),
        ...(place.indent === undefined ? {} : { paddingInlineStart: `${num(place.indent) * 9 + 3}px` }),
        verticalAlign: place.vertical === 'top' ? 'top' : place.vertical === 'center' ? 'middle' : 'bottom',
      },
      format: formats.get(id) ?? BUILT_IN[num(id)] ?? 'General',
      sided: side !== undefined,
      wraps: place.wrapText === '1' || place.wrapText === 'true',
    };
  });
}
