// A Word file as blocks to draw: paragraphs, tables and pictures, in the looks
// the file gives them. Pages end only where the author ended them.
import { type Theme, isHex } from './color';
import { type Link, type Parts, linked } from './parts';
import { type Mark, Lists, sign } from './wordLists';
import { type ParaLook, type RunLook, paraLook, px, runLook } from './wordLook';
import { Styles } from './wordStyles';
import { type Table, tableOf } from './wordTable';
import { type XmlNode, at, deep, num } from './xml';

export type Piece =
  | { readonly kind: 'words'; text: string; readonly look: RunLook; readonly href?: string }
  | { readonly kind: 'picture'; readonly url?: string; readonly alt: string; readonly width: number; readonly height: number }
  | { readonly kind: 'break' };
export interface Paragraph {
  readonly kind: 'paragraph';
  readonly look: ParaLook;
  readonly run: RunLook;
  readonly pieces: readonly Piece[];
  readonly mark?: Mark;
  /** The author ended the page here. */
  readonly last: boolean;
}
export type Block = Paragraph | Table;
export interface WordFile {
  readonly width: number;
  readonly height: number;
  /** Top, right, bottom, left. */
  readonly pad: readonly number[];
  readonly back?: string;
  readonly sheets: readonly (readonly Block[])[];
}

/** What stands around the words, not in them, or was taken out. */
const SKIPPED = new Set(['del', 'moveFrom', 'pPr', 'rPr', 'instrText', 'delText', 'sdtPr', 'sdtEndPr']);

/** What a table's style says for the words in it. */
export interface InTable {
  readonly run: RunLook;
  readonly para: ParaLook;
}

export class Reader {
  constructor(
    readonly styles: Styles,
    readonly lists: Lists,
    readonly links: Readonly<Record<string, Link>>,
    readonly parts: Parts,
  ) {}

  blocks(node: XmlNode, inTable?: InTable): Block[] {
    return node.kids.flatMap((kid): Block[] => {
      if (kid.name === 'p') return this.#paragraph(kid, inTable);
      if (kid.name === 'tbl') return [tableOf(kid, this)];
      return ['sdt', 'sdtContent', 'ins', 'moveTo', 'customXml', 'smartTag'].includes(kid.name) ? this.blocks(kid, inTable) : [];
    });
  }

  #paragraph(node: XmlNode, inTable?: InTable): Block[] {
    const pPr = at(node, 'pPr');
    const styleId = at(pPr, 'pStyle')?.attrs.val;
    const style = this.styles.of(styleId);
    const own = paraLook(pPr);
    const list = own.list ?? style.para.list;
    const mark = list === undefined || list === '0' ? undefined : this.lists.next(list, own.depth ?? style.para.depth ?? 0);
    // The table's style counts for a paragraph that names none of its own.
    const plain = styleId === undefined ? inTable : undefined;
    const look: ParaLook = { ...style.para, ...plain?.para, ...mark?.para, ...own };
    const run: RunLook = { ...inTable?.run, ...style.run, ...plain?.run };
    const pieces: Piece[] = [];
    const boxes: XmlNode[] = [];
    this.#runs(node, run, pieces, boxes);
    const shown =
      mark === undefined ? {} : { mark: { ...mark, run: { ...run, ...runLook(at(pPr, 'rPr'), this.styles.fonts), ...mark.run } } };
    const section = at(pPr, 'sectPr');
    const last =
      (section !== undefined && at(section, 'type')?.attrs.val !== 'continuous') || deep(node, 'br').some((br) => br.attrs.type === 'page');
    return [{ kind: 'paragraph', look, run, pieces, last, ...shown }, ...boxes.flatMap((box) => this.blocks(box))];
  }

  #runs(node: XmlNode, run: RunLook, out: Piece[], boxes: XmlNode[], href?: string): void {
    for (const kid of node.kids) {
      if (SKIPPED.has(kid.name)) continue;
      if (kid.name === 'r') {
        const rPr = at(kid, 'rPr');
        const look = { ...run, ...this.styles.inline(at(rPr, 'rStyle')?.attrs.val), ...runLook(rPr, this.styles.fonts) };
        if (look.hidden !== true) this.#words(kid, look, out, boxes, href);
      } else if (kid.name === 'hyperlink') {
        const link = this.links[kid.attrs['r:id'] ?? ''];
        this.#runs(kid, run, out, boxes, link?.outside && /^(https?|mailto):/i.test(link.target) ? link.target : undefined);
      } else this.#runs(kid, run, out, boxes, href);
    }
  }

  #words(node: XmlNode, look: RunLook, out: Piece[], boxes: XmlNode[], href?: string): void {
    const say = (text: string) => out.push({ kind: 'words', text, look, ...(href === undefined ? {} : { href }) });
    for (const kid of node.kids) {
      if (kid.name === 't') say(kid.text);
      else if (kid.name === 'tab') say('\t');
      else if (kid.name === 'noBreakHyphen') say('\u2011');
      else if (kid.name === 'sym') say(sign(String.fromCharCode(Number.parseInt(kid.attrs.char ?? 'f0b7', 16))));
      else if (kid.name === 'cr' || (kid.name === 'br' && kid.attrs.type !== 'page')) out.push({ kind: 'break' });
      else if (kid.name === 'AlternateContent') this.#words(kid.kids[0] ?? kid, look, out, boxes, href);
      else if (kid.name === 'drawing' || kid.name === 'pict' || kid.name === 'object') this.#drawing(kid, out, boxes);
    }
  }

  #drawing(node: XmlNode, out: Piece[], boxes: XmlNode[]): void {
    boxes.push(...deep(node, 'txbxContent'));
    const size = deep(node, 'extent')[0]?.attrs ?? deep(node, 'ext')[0]?.attrs;
    const style = deep(node, 'shape')[0]?.attrs.style ?? '';
    const points = (name: string) => (num(new RegExp(`(?:^|;)${name}:([\\d.]+)pt`).exec(style)?.[1]) * 4) / 3;
    for (const picture of [...deep(node, 'blip'), ...deep(node, 'imagedata')]) {
      const link = this.links[picture.attrs['r:embed'] ?? picture.attrs['r:id'] ?? ''];
      const url = link === undefined || link.outside ? undefined : this.parts.picture(link.target);
      out.push({
        kind: 'picture',
        alt: deep(node, 'docPr')[0]?.attrs.descr ?? '',
        width: num(size?.cx) / 9525 || points('width'),
        height: num(size?.cy) / 9525 || points('height'),
        ...(url === undefined ? {} : { url }),
      });
    }
  }
}

/** A page ends where the author ended it, and before a paragraph that wants a new one. */
function split(blocks: readonly Block[]): Block[][] {
  const sheets: Block[][] = [[]];
  for (const block of blocks) {
    if (block.kind === 'table') sheets.at(-1)!.push(block);
    else {
      if (block.look.newPage && sheets.at(-1)!.length > 0) sheets.push([]);
      // A paragraph that holds nothing but the break is no line of its own.
      if (!block.last || block.pieces.length > 0) sheets.at(-1)!.push(block);
      if (block.last) sheets.push([]);
    }
  }
  return sheets.filter((sheet, i) => i === 0 || sheet.length > 0);
}

export async function readWord(parts: Parts): Promise<WordFile> {
  const main = (await linked(parts, '', 'officeDocument')) ?? 'word/document.xml';
  const part = async (type: string) => {
    const path = await linked(parts, main, type);
    return path === undefined ? undefined : (await parts.xml(path))?.root;
  };
  const document = (await parts.xml(main))?.root;
  const body = at(document, 'document/body');
  if (body === undefined) throw new Error('no document in this file');
  const names = at(await part('theme'), 'theme/themeElements/fontScheme');
  const fonts: Theme = Object.fromEntries(['major', 'minor'].map((name) => [name, at(names, `${name}Font/latin`)?.attrs.typeface ?? '']));
  const reader = new Reader(
    new Styles(await part('styles'), fonts),
    new Lists(await part('numbering'), fonts),
    await parts.links(main),
    parts,
  );
  const page = at(body, 'sectPr');
  const [size, margin] = [at(page, 'pgSz')?.attrs, at(page, 'pgMar')?.attrs];
  const back = at(document, 'document/background')?.attrs.color;
  return {
    width: px(size?.w) || 816,
    height: px(size?.h) || 1056,
    pad: (['top', 'right', 'bottom', 'left'] as const).map((side) => (margin?.[side] === undefined ? 96 : Math.abs(px(margin[side])))),
    ...(isHex(back) ? { back: `#${back}` } : {}),
    sheets: split(reader.blocks(body)),
  };
}
