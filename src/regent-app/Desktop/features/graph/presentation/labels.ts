// Which names fit on the graph, and how a name breaks into lines. Pure: the
// canvas passes in a way to measure text.

export const LINE_H = 15;

/** Break a name into at most `lines` lines no wider than `width`, the last one
 * ending in … when there is more. Only a word too long for a line is cut. */
export function wrapName(
  name: string,
  width: number,
  lines: number,
  measure: (text: string) => number,
): string[] {
  const cut = (text: string): string => {
    let kept = text;
    // Word by word while there are words, then letter by letter.
    while (kept.length > 1 && measure(`${kept}…`) > width) kept = kept.replace(/\s+\S*$|.$/u, '');
    return `${kept.replace(/[\s.,;:]+$/, '')}…`;
  };
  const words = name.split(/\s+/).filter((w) => w !== '');
  const out: string[] = [];
  while (words.length > 0 && out.length < lines) {
    let line = words.shift()!;
    while (words.length > 0 && measure(`${line} ${words[0]}`) <= width) line += ` ${words.shift()!}`;
    const more = out.length === lines - 1 && words.length > 0;
    out.push(more || measure(line) > width ? cut(line) : line);
  }
  return out;
}

const CELL = 8;

/** A coarse map of what is already drawn on the screen. Names are offered to
 * it in order of importance; one that would touch another name, or another
 * memory's dot, is turned away. */
export class LabelGrid {
  private readonly cols: number;
  private readonly rows: number;
  private readonly cells: Int32Array;

  constructor(width: number, height: number) {
    this.cols = Math.max(1, Math.ceil(width / CELL));
    this.rows = Math.max(1, Math.ceil(height / CELL));
    this.cells = new Int32Array(this.cols * this.rows);
  }

  private each(x: number, y: number, w: number, h: number, visit: (cell: number) => boolean): boolean {
    const x1 = Math.min(this.cols - 1, Math.floor((x + w) / CELL));
    const y1 = Math.min(this.rows - 1, Math.floor((y + h) / CELL));
    for (let cy = Math.max(0, Math.floor(y / CELL)); cy <= y1; cy++)
      for (let cx = Math.max(0, Math.floor(x / CELL)); cx <= x1; cx++)
        if (!visit(cy * this.cols + cx)) return false;
    return true;
  }

  /** Take the space whatever is there: a dot, or a name that must show. */
  fill(owner: number, x: number, y: number, w: number, h: number): void {
    this.each(x, y, w, h, (cell) => {
      this.cells[cell] = owner + 1;
      return true;
    });
  }

  /** Take the space if it is free, apart from the owner's own dot. */
  claim(owner: number, x: number, y: number, w: number, h: number): boolean {
    const free = this.each(x, y, w, h, (cell) => this.cells[cell] === 0 || this.cells[cell] === owner + 1);
    if (free) this.fill(owner, x, y, w, h);
    return free;
  }
}
