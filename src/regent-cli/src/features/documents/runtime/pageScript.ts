// Runs INSIDE the locked page. measure.ts stringifies `measurePage` and its helpers,
// so none may use anything from their module's scope (`import type` lines are erased).
// It walks the laid-out page and returns a `Measured`.
import type { Block, ListMark, Measured, Mode, Paper, TextBlock } from "./measured.ts";
import type { PageLayout } from "./pageLayout.ts";
import type { PageRaster } from "./pageRaster.ts";
import type { PageStyle } from "./pageStyle.ts";

export async function measurePage(
  mode: Mode,
  style: PageStyle,
  layout: PageLayout,
  raster: PageRaster,
  paper: Paper | null,
): Promise<Measured> {
  const { hex, paint, faded, ground, edges, px, css, inline, runsOf } = style;
  const { state, at, inside, stack, cell, tile, columns, none } = layout;
  const pictures: Promise<void>[] = [];
  const heading = (el: Element) => /^H[1-6]$/.test(el.tagName);

  const lists = new Map<Element, number>();
  const mark = (li: Element): ListMark | null => {
    const s = css(li);
    const list = li.parentElement;
    if (li.tagName !== "LI" || s.listStyleType === "none" || !list) return null;
    const ordered = list.tagName === "OL";
    if (ordered && !lists.has(list)) lists.set(list, lists.size + 1);
    const items = [...list.children].filter((c) => c.tagName === "LI");
    return {
      id: ordered ? (lists.get(list) ?? 1) : 0,
      style: s.listStyleType,
      index: Number(list.getAttribute("start") ?? 1) + items.indexOf(li),
      color: paint(css(li, "::marker").color).color,
    };
  };

  /** Neighbouring inline nodes of `el` as one block of text. */
  const text = (el: Element, nodes: readonly Node[], z: number): TextBlock | null => {
    const [first, last] = [nodes[0], nodes[nodes.length - 1]];
    const runs = runsOf(nodes, el);
    if (!first || !last || !runs.some((r) => r.text.trim())) return null;
    const s = css(el);
    const lineHeight = s.lineHeight === "normal" ? px(s.fontSize) * 1.2 : px(s.lineHeight);
    const range = document.createRange();
    range.setStartBefore(first);
    range.setEndAfter(last);
    const seen = range.getBoundingClientRect();
    const lines = Math.max(1, Math.round(seen.height / lineHeight));
    const box = inside(el);
    // The lines' own place: right for text centred by flex, a table cell or a tall box.
    const y = seen.y + seen.height / 2 - (lines * lineHeight) / 2;
    const whole = nodes.length === el.childNodes.length || lines > 1;
    const [x, w] = whole ? [box.x, box.width] : [seen.x, seen.width];
    const centred = /flex|grid/.test(s.display) && /center/.test(s.justifyContent + s.placeItems);
    const align = centred ? "center" : s.textAlign.replace("-webkit-", "");
    const shade = hex(ground(el));
    return {
      kind: "text",
      ...at(new DOMRect(x, y, w, lines * lineHeight), z),
      tag: el.tagName.toLowerCase(),
      runs,
      align: (["center", "right", "justify"].includes(align)
        ? align
        : "left") as TextBlock["align"],
      lineHeight,
      lines,
      // Other framed text sits in a framed cell; a heading in a Word table would drop
      // out of the navigation pane, so it carries its own field and lines.
      shade: heading(el) && shade !== hex(ground(el.parentElement)) ? shade : null,
      edges: heading(el) ? edges(el) : none,
      list: first === el.firstChild ? mark(el) : null,
    };
  };

  const picture = (el: Element, out: Block[], z: number) => {
    const r = el.getBoundingClientRect();
    if (r.width < 1 || r.height < 1) return;
    const image: Block = { kind: "image", ...at(r, z), src: "", alt: el.getAttribute("alt") ?? "" };
    const made =
      el instanceof HTMLImageElement
        ? raster.photo(el, r.width, r.height)
        : el instanceof SVGElement
          ? raster.drawing(el, r.width, r.height)
          : raster.backdrop(el, r.width, r.height);
    // A picture that can't be drawn leaves its place empty (the writers skip it).
    pictures.push(made.then((src) => void Object.assign(image, { src })).catch(() => undefined));
    out.push(image);
  };

  /** Slides: an element's own fill and borders as shapes. */
  const shapes = (el: Element, out: Block[], z: number) => {
    const s = css(el);
    const r = el.getBoundingClientRect();
    if (r.width < 0.5 || r.height < 0.5) return;
    const clipped = s.backgroundClip.includes("text");
    const drawn = s.backgroundImage !== "none" && !clipped;
    if (drawn) picture(el, out, z);
    const fill = paint(s.backgroundColor);
    const alpha = drawn || clipped ? 0 : fill.alpha * faded(el);
    const lines = edges(el);
    const first = lines[0] ?? null;
    const ring = lines.every((l) => l && l.width === first?.width && l.color === first.color);
    const corner = px(s.borderTopLeftRadius);
    const radius = s.borderTopLeftRadius.endsWith("%")
      ? (corner / 100) * Math.min(r.width, r.height)
      : corner;
    if (alpha > 0 || ring) {
      const i = ring && first ? first.width / 2 : 0; // CSS draws inside the box, Office on its edge
      out.push({
        kind: "box",
        ...at(new DOMRect(r.x + i, r.y + i, r.width - 2 * i, r.height - 2 * i), z),
        fill: alpha > 0 ? { color: fill.color, alpha } : null,
        line: ring ? first : null,
        radius,
      });
    }
    if (ring) return;
    lines.forEach((line, i) => {
      if (!line) return;
      const w = line.width;
      const [x, y] = [i === 1 ? r.right - w : r.x, i === 2 ? r.bottom - w : r.y];
      const side = i % 2 ? new DOMRect(x, y, w, r.height) : new DOMRect(x, y, r.width, w);
      const color = { color: line.color, alpha: 1 };
      out.push({ kind: "box", ...at(side, z), fill: color, line: null, radius: 0 });
    });
  };

  const filled = (el: Element) => {
    const blocks: Block[] = [];
    children(el, blocks, 0);
    return blocks;
  };
  const table = (el: HTMLTableElement, out: Block[]) => {
    const rows = [...el.rows].map((row) => [...row.cells]).filter((row) => row.length);
    const [top, end] = [rows[0]?.[0], rows[rows.length - 1]?.[0]];
    const under = el.caption && css(el.caption).captionSide === "bottom";
    if (el.caption && !under) walk(el.caption, out, 0);
    if (top && end) {
      const [r, y] = [el.getBoundingClientRect(), top.getBoundingClientRect().top];
      const box = new DOMRect(r.x, y, r.width, end.getBoundingClientRect().bottom - y);
      out.push(tile(rows, box, filled));
    }
    if (el.caption && under) walk(el.caption, out, 0);
  };

  function children(el: Element, out: Block[], z: number) {
    const side = columns(el, filled);
    if (side) return void out.push(side);
    let line: Node[] = [];
    const flush = () => {
      while (line[0] && !line[0].textContent?.trim()) line.shift();
      const block = text(el, line, z);
      if (block) out.push(block);
      line = [];
    };
    for (const node of el.childNodes) {
      if (inline(node)) line.push(node);
      else if (node instanceof Element) {
        flush();
        walk(node, out, z);
      }
    }
    flush();
  }

  function walk(el: Element, out: Block[], outer: number): void {
    const s = css(el);
    if (s.display === "none" || s.visibility === "hidden" || el.tagName === "STYLE") return;
    // Positioned elements paint over their neighbours; a z-index says how far.
    const z =
      outer + (s.zIndex === "auto" ? (s.position === "static" ? 0 : 0.001) : Number(s.zIndex));
    const breaks = (value: string) => ["page", "always", "left", "right"].includes(value);
    if (breaks(s.breakBefore)) state.pageBreak = true;
    const chart = el.getAttribute("data-chart");
    if (chart && mode === "slides") {
      const [color, ink] = [paint(s.color).color, paint(css(el.parentElement ?? el).color).color];
      try {
        const look = { color, ink, ground: hex(ground(el)), spec: JSON.parse(chart) };
        out.push({ kind: "chart", ...at(el.getBoundingClientRect(), z), ...look });
      } catch {
        /* a broken chart leaves its place empty */
      }
    } else if (el.matches("img,svg")) picture(el, out, z);
    else if (mode === "slides") {
      shapes(el, out, z);
      children(el, out, z);
    } else if (el instanceof HTMLTableElement) table(el, out);
    else {
      const field = hex(ground(el)) !== hex(ground(el.parentElement));
      const plain = heading(el) && [...el.childNodes].every(inline);
      if (!plain && (field || edges(el).some(Boolean))) {
        const r = el.getBoundingClientRect();
        const placed = at(r);
        const rows = [[cell(el, filled(el), 1)]];
        out.push({ kind: "table", ...placed, widths: [r.width], rows });
      } else children(el, out, z);
    }
    if (breaks(s.breakAfter)) state.pageBreak = true;
  }

  const slides = [...document.querySelectorAll("section.slide")];
  const pages = (mode === "slides" ? slides : [document.body]).map((root) => {
    const r = root.getBoundingClientRect();
    Object.assign(state, { x: r.x, y: r.y });
    const blocks: Block[] = [];
    if (mode === "slides" && css(root).backgroundImage !== "none") picture(root, blocks, -1e6);
    children(root, blocks, 0);
    if (mode === "flow") stack(blocks, r);
    else blocks.sort((a, b) => a.z - b.z);
    return { background: hex(ground(root)), notes: root.getAttribute("data-notes") ?? "", blocks };
  });
  await Promise.all(pictures);
  return { paper, pages };
}
