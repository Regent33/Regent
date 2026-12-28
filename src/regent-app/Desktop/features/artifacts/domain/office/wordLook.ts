// How words, paragraphs and cells of a Word file look, from what one tag of the
// file says. wordStyles.ts puts what the styles say beneath it.
import { type Theme, isHex } from './color';
import { type XmlNode, at, isOn, num } from './xml';

export interface RunLook {
  bold?: boolean;
  italic?: boolean;
  under?: boolean;
  strike?: boolean;
  caps?: boolean;
  hidden?: boolean;
  color?: string;
  back?: string;
  font?: string;
  /** In px. */
  size?: number;
  shift?: 'super' | 'sub';
}
/** One side of a box: `1px solid #333333`, or `none`. */
export type Edge = string;
export interface Edges {
  top?: Edge;
  right?: Edge;
  bottom?: Edge;
  left?: Edge;
  insideH?: Edge;
  insideV?: Edge;
}
export interface ParaLook {
  align?: 'left' | 'center' | 'right' | 'justify';
  before?: number;
  after?: number;
  left?: number;
  right?: number;
  /** The first line's own indent; below zero it hangs out. */
  first?: number;
  /** `1.15`, or `18px`. */
  line?: string;
  level?: number;
  list?: string;
  depth?: number;
  newPage?: boolean;
  close?: boolean;
  back?: string;
  edges?: Edges;
}
export interface CellLook {
  back?: string;
  edges?: Edges;
  middle?: 'middle' | 'bottom';
  pad?: Edges;
}

/** Word counts in twentieths of a point: 15 to a px. */
export const px = (twips: string | undefined): number => num(twips) / 15;
const color = (value: string | undefined) => (isHex(value) ? `#${value}` : undefined);
const MARKER: Record<string, string> = {
  yellow: '#ffff00',
  green: '#00ff00',
  cyan: '#00ffff',
  magenta: '#ff00ff',
  red: '#ff0000',
  blue: '#0000ff',
  lightGray: '#c0c0c0',
  darkGray: '#808080',
};
const LINES: Record<string, string> = { dashed: 'dashed', dotted: 'dotted', double: 'double', dashSmallGap: 'dashed' };

/** Leaves out what is not said, so it doesn't cover what stands beneath. */
const said = <T extends object>(look: { [K in keyof T]: T[K] | undefined }): T =>
  Object.fromEntries(Object.entries(look).filter(([, value]) => value !== undefined)) as T;

const back = (node: XmlNode | undefined) => color(at(node, 'shd')?.attrs.fill);

export function runLook(rPr: XmlNode | undefined, fonts: Theme = {}): RunLook {
  if (rPr === undefined) return {};
  const on = (name: string) => (at(rPr, name) === undefined ? undefined : isOn(at(rPr, name)));
  const font = at(rPr, 'rFonts')?.attrs;
  const shift = at(rPr, 'vertAlign')?.attrs.val;
  const size = at(rPr, 'sz')?.attrs.val;
  return said<RunLook>({
    bold: on('b'),
    italic: on('i'),
    under: on('u'),
    strike: on('strike') ?? on('dstrike'),
    caps: on('caps'),
    hidden: on('vanish'),
    color: color(at(rPr, 'color')?.attrs.val),
    back: MARKER[at(rPr, 'highlight')?.attrs.val ?? ''] ?? back(rPr),
    font:
      font?.ascii ??
      font?.hAnsi ??
      (font?.asciiTheme === undefined ? undefined : fonts[font.asciiTheme.startsWith('major') ? 'major' : 'minor']),
    // Half points: 1.5 to a px.
    size: size === undefined ? undefined : num(size) / 1.5,
    shift: shift === 'superscript' ? 'super' : shift === 'subscript' ? 'sub' : undefined,
  });
}

function edge(node: XmlNode | undefined): Edge | undefined {
  if (node === undefined) return undefined;
  const kind = node.attrs.val ?? 'none';
  if (kind === 'none' || kind === 'nil') return 'none';
  return `${Math.max(1, num(node.attrs.sz, 4) / 6).toFixed(1)}px ${LINES[kind] ?? 'solid'} ${color(node.attrs.color) ?? '#000000'}`;
}
const edges = (node: XmlNode | undefined): Edges | undefined =>
  node &&
  said<Edges>({
    top: edge(at(node, 'top')),
    right: edge(at(node, 'right') ?? at(node, 'end')),
    bottom: edge(at(node, 'bottom')),
    left: edge(at(node, 'left') ?? at(node, 'start')),
    insideH: edge(at(node, 'insideH')),
    insideV: edge(at(node, 'insideV')),
  });

export function paraLook(pPr: XmlNode | undefined): ParaLook {
  if (pPr === undefined) return {};
  const [gap, indent, list] = [at(pPr, 'spacing')?.attrs, at(pPr, 'ind')?.attrs, at(pPr, 'numPr')];
  const length = (value: string | undefined) => (value === undefined ? undefined : px(value));
  const align = at(pPr, 'jc')?.attrs.val;
  const level = at(pPr, 'outlineLvl')?.attrs.val;
  const line =
    gap?.line === undefined
      ? undefined
      : gap.lineRule === 'exact' || gap.lineRule === 'atLeast'
        ? `${px(gap.line)}px`
        : String(num(gap.line) / 240);
  return said<ParaLook>({
    align:
      align === undefined
        ? undefined
        : align === 'center'
          ? 'center'
          : align === 'right' || align === 'end'
            ? 'right'
            : align === 'both'
              ? 'justify'
              : 'left',
    before: length(gap?.before),
    after: length(gap?.after),
    line,
    left: length(indent?.left ?? indent?.start),
    right: length(indent?.right ?? indent?.end),
    first: indent?.hanging === undefined ? length(indent?.firstLine) : -px(indent.hanging),
    level: level === undefined || num(level) > 5 ? undefined : num(level) + 1,
    list: at(list, 'numId')?.attrs.val,
    depth: at(list, 'ilvl') === undefined ? undefined : num(at(list, 'ilvl')!.attrs.val),
    newPage: at(pPr, 'pageBreakBefore') === undefined ? undefined : isOn(at(pPr, 'pageBreakBefore')),
    close: at(pPr, 'contextualSpacing') === undefined ? undefined : isOn(at(pPr, 'contextualSpacing')),
    back: back(pPr),
    edges: edges(at(pPr, 'pBdr')),
  });
}

export function cellLook(node: XmlNode | undefined): CellLook {
  const middle = at(node, 'vAlign')?.attrs.val;
  const room = at(node, 'tcMar') ?? at(node, 'tblCellMar');
  const side = (...names: string[]) => names.map((name) => at(room, name)).find(Boolean)?.attrs.w;
  const pad =
    room &&
    Object.fromEntries(
      [
        ['top', side('top')],
        ['right', side('right', 'end')],
        ['bottom', side('bottom')],
        ['left', side('left', 'start')],
      ]
        .filter(([, w]) => w !== undefined)
        .map(([name, w]) => [name, `${px(w)}px`]),
    );
  return said<CellLook>({
    back: back(node),
    edges: edges(at(node, 'tcBorders') ?? at(node, 'tblBorders')),
    middle: middle === 'center' ? 'middle' : middle === 'bottom' ? 'bottom' : undefined,
    pad,
  });
}

/** One look over another; the sides of a box are kept one by one. */
export const over = (below: CellLook, above: CellLook): CellLook => ({
  ...below,
  ...above,
  edges: { ...below.edges, ...above.edges },
  pad: { ...below.pad, ...above.pad },
});
