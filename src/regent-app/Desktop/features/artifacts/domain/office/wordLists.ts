// The numbers and dots in front of list lines: Word keeps how they count in a
// part of its own, and every line only says which list and how deep.
import type { Theme } from './color';
import { type ParaLook, type RunLook, paraLook, runLook } from './wordLook';
import { type XmlNode, at, every, num } from './xml';

/** Signs of the Symbol and Wingdings fonts, which other systems don't have. */
const SIGNS: Record<string, string> = {
  '\uf0b7': '•',
  '\uf0a7': '▪',
  '\uf0d8': '➢',
  '\uf0fc': '✓',
  '\uf0a8': '◻',
  '\uf06f': '◻',
  '\uf076': '❖',
};
export const sign = (text: string) => text.replace(/[\uf000-\uf0ff]/g, (c) => SIGNS[c] ?? '•');

const ROMAN: readonly (readonly [number, string])[] = [
  [1000, 'm'],
  [900, 'cm'],
  [500, 'd'],
  [400, 'cd'],
  [100, 'c'],
  [90, 'xc'],
  [50, 'l'],
  [40, 'xl'],
  [10, 'x'],
  [9, 'ix'],
  [5, 'v'],
  [4, 'iv'],
  [1, 'i'],
];

/** `3` as `3`, `c`, `iii`: how Word and PowerPoint count. */
export function counted(n: number, format: string): string {
  if (/letter/i.test(format)) {
    const letter = String.fromCharCode(97 + ((n - 1) % 26)).repeat(Math.min(20, Math.ceil(n / 26)));
    return format.startsWith('upper') ? letter.toUpperCase() : letter;
  }
  if (/roman/i.test(format)) {
    let [left, text] = [Math.min(n, 3999), ''];
    for (const [value, letters] of ROMAN) for (; left >= value; left -= value) text += letters;
    return format.startsWith('upper') ? text.toUpperCase() : text;
  }
  return format === 'decimalZero' && n < 10 ? `0${n}` : String(n);
}

export interface Mark {
  readonly text: string;
  readonly run: RunLook;
  readonly para: ParaLook;
}

export class Lists {
  readonly #kinds: Map<string, XmlNode>;
  readonly #lists: Map<string, XmlNode>;
  /** How far each kind of list has counted, by depth. Lists of one kind go on from each other. */
  readonly #counts = new Map<string, number[]>();
  readonly #begun = new Set<string>();

  constructor(
    root: XmlNode | undefined,
    readonly fonts: Theme,
  ) {
    const all = at(root, 'numbering');
    this.#kinds = new Map(every(all, 'abstractNum').map((kind) => [kind.attrs.abstractNumId ?? '', kind]));
    this.#lists = new Map(every(all, 'num').map((list) => [list.attrs.numId ?? '', list]));
  }

  /** What stands in front of the next line of this list. */
  next(id: string, depth: number): Mark | undefined {
    const list = this.#lists.get(id);
    const kindId = at(list, 'abstractNumId')?.attrs.val ?? '';
    const levels = every(this.#kinds.get(kindId), 'lvl');
    const levelAt = (d: number) => {
      const own = every(list, 'lvlOverride').find((o) => num(o.attrs.ilvl) === d);
      return at(own, 'lvl') ?? levels.find((l) => num(l.attrs.ilvl) === d);
    };
    const level = levelAt(depth);
    if (level === undefined) return undefined;
    const counts = this.#counts.get(kindId) ?? [];
    this.#counts.set(kindId, counts);
    if (!this.#begun.has(id)) {
      this.#begun.add(id);
      for (const o of every(list, 'lvlOverride')) if (at(o, 'startOverride')) counts.length = Math.min(counts.length, num(o.attrs.ilvl));
    }
    const start = (d: number) => {
      const own = every(list, 'lvlOverride').find((o) => num(o.attrs.ilvl) === d);
      return num(at(own, 'startOverride')?.attrs.val ?? at(levelAt(d), 'start')?.attrs.val, 1);
    };
    counts[depth] = counts[depth] === undefined ? start(depth) : counts[depth]! + 1;
    counts.length = depth + 1;
    const format = (d: number) => at(levelAt(d), 'numFmt')?.attrs.val ?? 'decimal';
    const words = at(level, 'lvlText')?.attrs.val ?? '';
    const run = runLook(at(level, 'rPr'), this.fonts);
    if (format(depth) === 'bullet') delete run.font;
    const text =
      format(depth) === 'bullet'
        ? sign(words)
        : words.replace(/%(\d)/g, (_, n: string) => counted(counts[Number(n) - 1] ?? start(Number(n) - 1), format(Number(n) - 1)));
    return { text: format(depth) === 'none' ? '' : text, run, para: paraLook(at(level, 'pPr')) };
  }
}
