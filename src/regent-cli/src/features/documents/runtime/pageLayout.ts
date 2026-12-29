// Runs INSIDE the locked page, like pageScript.ts. Where things are: boxes relative to
// the slide or page, the gaps between them, Word's columns, and the paper itself.
import type { Block, Edges, Mode, Paper, Placed, TableBlock, TableCell } from "./measured.ts";
import type { PageStyle } from "./pageStyle.ts";

export type PageLayout = ReturnType<typeof pageLayout>;

export function pageLayout(mode: Mode, style: PageStyle) {
  const { hex, ground, edges, px, css } = style;
  const none: Edges = [null, null, null, null];
  const state = { x: 0, y: 0, pageBreak: false };

  /** A block's place on its page. The next block after a page break carries it. */
  const at = (r: DOMRect, z = 0): Placed => {
    const box = { x: r.x - state.x, y: r.y - state.y, w: r.width, h: r.height };
    const placed = { ...box, before: 0, left: 0, right: 0, pageBreak: state.pageBreak, z };
    state.pageBreak = false;
    return placed;
  };
  /** The box inside an element's padding and borders. */
  const inside = (el: Element) => {
    const s = css(el);
    const r = el.getBoundingClientRect();
    const [t, ri, b, l] = ["top", "right", "bottom", "left"].map(
      (k) => px(s.getPropertyValue(`padding-${k}`)) + px(s.getPropertyValue(`border-${k}-width`)),
    ) as [number, number, number, number];
    return new DOMRect(r.x + l, r.y + t, r.width - l - ri, r.height - t - b);
  };
  /** The gap above each block and the room at both sides, from the boxes themselves. */
  const stack = (blocks: Block[], within: DOMRect) => {
    let end = within.y - state.y;
    for (const b of blocks) {
      b.before = Math.max(0, b.y - end);
      b.left = b.x - (within.x - state.x);
      b.right = within.right - state.x - (b.x + b.w);
      end = Math.max(end, b.y + b.h);
    }
    return blocks;
  };

  const shadeOf = (el: Element) => {
    const shade = hex(ground(el));
    return shade === hex(ground(document.body)) ? null : shade;
  };
  const cell = (el: Element, blocks: Block[], span: number, right?: number): TableCell => {
    const r = el.getBoundingClientRect();
    return {
      blocks: stack(blocks, new DOMRect(r.x, r.y, (right ?? r.right) - r.x, r.height)),
      shade: shadeOf(el),
      span,
      edges: edges(el),
      after: px(css(el).paddingBottom),
    };
  };
  const blank = (span: number, after = 0): TableCell => ({
    ...{ blocks: [], shade: null, edges: none },
    ...{ span, after },
  });
  /** Rows of side-by-side boxes as one table. Every left and right side is a column
   * line, so gaps, offsets and boxes that span several others all keep their place. */
  const tile = (
    rows: readonly Element[][],
    box: DOMRect,
    fill: (el: Element) => Block[],
  ): TableBlock => {
    const placed = at(box);
    const rect = (el: Element) => el.getBoundingClientRect();
    const lines: number[] = [];
    for (const x of [box, ...rows.flat().map(rect)]
      .flatMap((r) => [r.left, r.right])
      .sort((a, b) => a - b))
      if (!lines.length || x - (lines[lines.length - 1] ?? 0) > 3) lines.push(x);
    const column = (x: number) =>
      lines.reduce(
        (best, line, i) => (Math.abs(line - x) < Math.abs((lines[best] ?? 0) - x) ? i : best),
        0,
      );
    const total = lines.length - 1;
    const out: TableCell[][] = [];
    let bottom = box.top;
    for (const row of rows) {
      const gap = Math.min(...row.map((el) => rect(el).top)) - bottom;
      if (gap > 3) out.push([blank(total, gap)]);
      bottom = Math.max(...row.map((el) => rect(el).bottom));
      const cells: TableCell[] = [];
      let next = 0;
      for (const el of row) {
        const from = Math.max(next, column(rect(el).left));
        if (from >= total) break;
        // A plain cell takes the gap after it: Word's letters are a hair wider, and a
        // line that just fits here would wrap there.
        const after = row[row.indexOf(el) + 1];
        const plain = !shadeOf(el) && !edges(el).some(Boolean);
        const end = plain ? (after ? column(rect(after).left) : total) : column(rect(el).right);
        const to = Math.min(total, Math.max(from + 1, end));
        if (from > next) cells.push(blank(from - next));
        cells.push(cell(el, fill(el), to - from, lines[to]));
        next = to;
      }
      if (next < total) cells.push(blank(total - next));
      out.push(cells);
    }
    const widths = lines.slice(1).map((x, i) => x - (lines[i] ?? 0));
    return { kind: "table", ...placed, widths, rows: out };
  };
  /** Side-by-side children of a flex or grid container; null when they only stack. */
  const columns = (el: Element, fill: (el: Element) => Block[]) => {
    if (mode !== "flow" || !/flex|grid/.test(css(el).display)) return null;
    const rows: Element[][] = [];
    for (const kid of el.children) {
      const r = kid.getBoundingClientRect();
      // Same row when it starts beside the previous child, not under it.
      const row = rows[rows.length - 1];
      const before = row?.[row.length - 1]?.getBoundingClientRect();
      if (row && before && r.left >= before.right - 1 && r.top < before.bottom) row.push(kid);
      else rows.push([kid]);
    }
    return rows.some((row) => row.length > 1) ? tile(rows, inside(el), fill) : null;
  };

  return { state, at, inside, stack, cell, tile, columns, none };
}

/** Word only: the paper from the design's `@page`. The body's own padding joins the
 * margins (a full-bleed PDF has `margin: 0` and a padded body), then the text column is
 * pinned to what is left, so Word wraps lines where the PDF does. */
export function pagePaper(): Paper {
  const probe = document.createElement("div");
  probe.style.cssText = "position:absolute;visibility:hidden";
  document.body.appendChild(probe);
  const length = (value: string) => {
    probe.style.width = "0";
    probe.style.width = value;
    return probe.getBoundingClientRect().width;
  };
  const sizes: Record<string, [string, string]> = {
    a3: ["297mm", "420mm"],
    a4: ["210mm", "297mm"],
    a5: ["148mm", "210mm"],
    letter: ["8.5in", "11in"],
    legal: ["8.5in", "14in"],
  };
  let size = "a4";
  let margins = ["18mm", "16mm", "18mm", "16mm"];
  for (const rule of [...document.styleSheets].flatMap((sheet) => [...sheet.cssRules])) {
    if (!(rule instanceof CSSPageRule) || rule.selectorText) continue;
    size = rule.style.getPropertyValue("size").toLowerCase() || size;
    margins = margins.map(
      (old, i) =>
        rule.style.getPropertyValue(`margin-${["top", "right", "bottom", "left"][i]}`) || old,
    );
  }
  const words = size.split(/\s+/);
  const named = words.map((word) => sizes[word]).find(Boolean);
  const [a, b] =
    named ??
    (/^[\d.]/.test(size) ? [words[0] ?? "", words[1] ?? words[0] ?? ""] : ["210mm", "297mm"]);
  let [w, h] = [length(a), length(b)];
  if (words.includes("landscape") && w < h) [w, h] = [h, w];

  const s = getComputedStyle(document.body);
  const own = ["top", "right", "bottom", "left"].map(
    (k) =>
      Number.parseFloat(s.getPropertyValue(`padding-${k}`)) +
      Number.parseFloat(s.getPropertyValue(`margin-${k}`)),
  );
  // A quarter inch at least: less than that and most printers cut the text.
  const room = margins.map((m, i) => Math.max(24, length(m) + (own[i] || 0)));
  probe.remove();
  for (const el of [document.documentElement, document.body])
    for (const name of ["margin", "padding", "max-width", "min-width"])
      el.style.setProperty(
        name,
        name.startsWith("m") && name !== "margin" ? "none" : "0",
        "important",
      );
  document.documentElement.style.setProperty(
    "width",
    `${w - (room[1] ?? 0) - (room[3] ?? 0)}px`,
    "important",
  );
  document.body.style.setProperty("width", "auto", "important");
  return { w, h, margins: room };
}
