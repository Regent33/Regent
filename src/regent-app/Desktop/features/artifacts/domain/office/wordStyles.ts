// The styles of a Word file. One is built on another, so a look is what the file
// says for all, then each style of the chain in turn.
import type { Theme } from './color';
import { type CellLook, type ParaLook, type RunLook, cellLook, over, paraLook, runLook } from './wordLook';
import { type XmlNode, at, every } from './xml';

export interface TableLook {
  cell: CellLook;
  run: RunLook;
  para: ParaLook;
  parts: Record<string, { cell: CellLook; run: RunLook }>;
}

export class Styles {
  readonly #styles: Map<string, XmlNode>;
  readonly #plain: string | undefined;
  readonly run: RunLook;
  readonly para: ParaLook;

  constructor(
    root: XmlNode | undefined,
    readonly fonts: Theme,
  ) {
    const all = every(at(root, 'styles'), 'style');
    this.#styles = new Map(all.map((style) => [style.attrs.styleId ?? '', style]));
    this.#plain = all.find((s) => s.attrs.type === 'paragraph' && s.attrs.default === '1')?.attrs.styleId;
    this.run = runLook(at(root, 'styles/docDefaults/rPrDefault/rPr'), fonts);
    this.para = paraLook(at(root, 'styles/docDefaults/pPrDefault/pPr'));
  }

  /** The style and what it is built on, the lowest first. */
  #chain(id: string | undefined): XmlNode[] {
    const chain: XmlNode[] = [];
    for (
      let style = this.#styles.get(id ?? '');
      style !== undefined && !chain.includes(style);
      style = this.#styles.get(at(style, 'basedOn')?.attrs.val ?? '')
    )
      chain.unshift(style);
    return chain;
  }

  of(id: string | undefined): { run: RunLook; para: ParaLook } {
    const chain = this.#chain(id ?? this.#plain);
    const name = at(chain.at(-1), 'name')?.attrs.val ?? '';
    const level = /^heading ([1-6])$/i.exec(name)?.[1] ?? (/^title$/i.test(name) ? '1' : undefined);
    const para = Object.assign({}, this.para, ...chain.map((s) => paraLook(at(s, 'pPr')))) as ParaLook;
    return {
      run: Object.assign({}, this.run, ...chain.map((s) => runLook(at(s, 'rPr'), this.fonts))),
      para: level === undefined ? para : { ...para, level: Number(level) },
    };
  }

  /** A run's own named style, on top of its paragraph's. */
  inline(id: string | undefined): RunLook {
    return id === undefined ? {} : Object.assign({}, ...this.#chain(id).map((s) => runLook(at(s, 'rPr'), this.fonts)));
  }

  table(id: string | undefined): TableLook {
    const look: TableLook = { cell: {}, run: {}, para: {}, parts: {} };
    for (const style of this.#chain(id)) {
      look.cell = over(over(look.cell, cellLook(at(style, 'tblPr'))), cellLook(at(style, 'tcPr')));
      Object.assign(look.run, runLook(at(style, 'rPr'), this.fonts));
      Object.assign(look.para, paraLook(at(style, 'pPr')));
      for (const part of every(style, 'tblStylePr')) {
        const below = look.parts[part.attrs.type ?? ''] ?? { cell: {}, run: {} };
        look.parts[part.attrs.type ?? ''] = {
          cell: over(below.cell, cellLook(at(part, 'tcPr'))),
          run: { ...below.run, ...runLook(at(part, 'rPr'), this.fonts) },
        };
      }
    }
    return look;
  }
}
