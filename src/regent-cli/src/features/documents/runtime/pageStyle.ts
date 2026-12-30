// Runs INSIDE the locked page, like pageScript.ts: measure.ts stringifies it, so it
// may not use anything from this module's scope (the `import type` is erased). It
// reads computed style: colours as the eye sees them, and text as styled runs.
import type { Line, Mode, Paint, Run } from "./measured.ts";

export type PageStyle = ReturnType<typeof pageStyle>;

export function pageStyle(mode: Mode) {
  const ctx = document.createElement("canvas").getContext("2d", { willReadFrequently: true });
  if (!ctx) throw new Error("no 2d canvas");
  type Rgb = readonly number[];
  const hex = (c: Rgb) =>
    [0, 1, 2]
      .map((i) => (c[i] ?? 0).toString(16).padStart(2, "0"))
      .join("")
      .toUpperCase();
  const paints = new Map<string, Paint & { rgb: Rgb }>();
  // Any CSS colour (rgb, oklch, color-mix…) → sRGB, by painting one pixel.
  const paint = (color: string) => {
    let hit = paints.get(color);
    if (!hit) {
      ctx.clearRect(0, 0, 1, 1);
      ctx.fillStyle = "#000";
      ctx.fillStyle = color;
      ctx.fillRect(0, 0, 1, 1);
      const rgb = [...ctx.getImageData(0, 0, 1, 1).data];
      hit = { color: hex(rgb), alpha: (rgb[3] ?? 0) / 255, rgb };
      paints.set(color, hit);
    }
    return hit;
  };
  const px = (v: string) => Number.parseFloat(v) || 0;
  const css = (el: Element, pseudo?: string) => getComputedStyle(el, pseudo);
  const over = (rgb: Rgb, alpha: number, under: Rgb) =>
    [0, 1, 2].map((i) => Math.round((rgb[i] ?? 0) * alpha + (under[i] ?? 255) * (1 - alpha)));
  // `opacity` isn't inherited, but it fades everything inside.
  const faded = (el: Element | null): number =>
    el ? Number(css(el).opacity) * faded(el.parentElement) : 1;
  // The colour actually visible behind an element: every ancestor's fill, composited.
  const grounds = new WeakMap<Element, Rgb>();
  const ground = (el: Element | null): Rgb => {
    if (!el) return [255, 255, 255];
    let g = grounds.get(el);
    if (!g) {
      const fill = paint(css(el).backgroundColor);
      g = over(fill.rgb, fill.alpha, ground(el.parentElement));
      grounds.set(el, g);
    }
    return g;
  };
  /** The visible borders: top, right, bottom, left. */
  const edges = (el: Element): (Line | null)[] => {
    const s = css(el);
    return ["top", "right", "bottom", "left"].map((side) => {
      const width = px(s.getPropertyValue(`border-${side}-width`));
      const color = paint(s.getPropertyValue(`border-${side}-color`));
      const off = ["none", "hidden"].includes(s.getPropertyValue(`border-${side}-style`));
      if (off || width === 0 || color.alpha === 0) return null;
      return { width, color: hex(over(color.rgb, color.alpha, ground(el))) };
    });
  };
  const opaque = "img,svg,canvas,table,hr,[data-chart]";
  const flat = (el: Element): boolean =>
    ["inline", "contents", ...(mode === "flow" ? ["inline-block", "inline-flex"] : [])].includes(
      css(el).display,
    ) &&
    !el.matches(opaque) &&
    [...el.children].every(flat);
  /** Text, or an element that only styles text: it sits in its parent's lines. */
  const inline = (n: Node) => n.nodeType === Node.TEXT_NODE || (n instanceof Element && flat(n));

  const above = (node: Node, root: Element, test: (el: Element) => boolean): Element | null => {
    for (let e = node instanceof Element ? node : node.parentElement; e; e = e.parentElement) {
      if (test(e)) return e;
      if (e === root) break;
    }
    return null;
  };
  // `color: transparent` over a clipped gradient is a common headline: Office has no
  // such text, so it takes the gradient's first colour.
  const inkOf = (s: CSSStyleDeclaration, el: Element) => {
    const own = paint(s.webkitTextFillColor || s.color);
    if (own.alpha > 0) return own;
    const clip = above(el, document.body, (e) => css(e).backgroundImage !== "none");
    const first = clip && /(?:rgba?|color|okl\w+|hsla?)\([^)]*\)/.exec(css(clip).backgroundImage);
    return first ? paint(first[0]) : own;
  };
  /** Office knows no `monospace`: a family without a name gets the usual one. */
  const family = (list: string) => {
    const name = (list.split(",")[0] ?? "").replace(/["']/g, "").trim();
    if (/^(ui-)?monospace$/.test(name)) return "Consolas";
    if (/^(ui-)?serif$/.test(name)) return "Georgia";
    return /^((ui-)?sans-serif|(-apple-)?system(-ui)?)$/.test(name) ? "Segoe UI" : name;
  };
  const run = (text: string, s: CSSStyleDeclaration, node: Node, root: Element): Run => {
    const parent = (node instanceof Element ? node : node.parentElement) ?? root;
    const mark =
      parent !== root ? above(node, root, (e) => paint(css(e).backgroundColor).alpha > 0) : null;
    const ink = inkOf(s, parent);
    const small = above(node, root, (e) => /^(super|sub)$/.test(css(e).verticalAlign));
    const line = (name: string) =>
      // Not inherited in computed style: `<u><b>x</b></u>` has a plain <b>.
      above(node, root, (e) => css(e).textDecorationLine.includes(name)) !== null;
    return {
      text,
      font: family(s.fontFamily),
      size: px((small?.parentElement ? css(small.parentElement) : s).fontSize),
      bold: Number(s.fontWeight) >= 600,
      italic: s.fontStyle === "italic",
      underline: line("underline"),
      strike: line("line-through"),
      shift: small ? (css(small).verticalAlign as Run["shift"]) : null,
      ...(mode === "slides"
        ? { color: ink.color, alpha: ink.alpha * faded(parent) }
        : { color: hex(over(ink.rgb, ink.alpha * faded(parent), ground(parent))), alpha: 1 }),
      spacing: px(s.letterSpacing),
      highlight: mark && mark !== root ? hex(ground(mark)) : null,
      link:
        above(node, document.body, (e) =>
          /^(https?|mailto|tel):/.test(e.getAttribute("href") ?? ""),
        )?.getAttribute("href") ?? null,
      br: false,
    };
  };
  const cased = (text: string, s: CSSStyleDeclaration) => {
    const out = s.whiteSpace.startsWith("pre") ? text : text.replace(/\s+/g, " ");
    if (s.textTransform === "uppercase") return out.toUpperCase();
    if (s.textTransform === "lowercase") return out.toLowerCase();
    return s.textTransform === "capitalize"
      ? out.replace(/\b\p{L}/gu, (c) => c.toUpperCase())
      : out;
  };
  /** The styled runs of some neighbouring inline nodes of `root`. */
  const runsOf = (nodes: readonly Node[], root: Element): Run[] => {
    const out: Run[] = [];
    const ornament = (el: Element, pseudo: "::before" | "::after") => {
      const s = css(el, pseudo);
      if (!/^".+"$/.test(s.content) || s.position === "absolute") return;
      try {
        out.push(run(cased(JSON.parse(s.content), s), s, el, root));
      } catch {
        /* an escape JSON can't read: drop the ornament, keep the text */
      }
    };
    const turn = () => out.push({ ...run("", css(root), root, root), br: true });
    const visit = (node: Node) => {
      if (node instanceof Element) {
        if (css(node).display === "none") return;
        if (node.tagName === "BR") return void turn();
        ornament(node, "::before");
        node.childNodes.forEach(visit);
        ornament(node, "::after");
        return;
      }
      if (node.nodeType !== Node.TEXT_NODE) return;
      const s = css(node.parentElement ?? root);
      const last = out[out.length - 1];
      let text = cased(node.textContent ?? "", s);
      if (!last || last.br || last.text.endsWith(" "))
        text = s.whiteSpace.startsWith("pre") ? text : text.trimStart();
      // What is left of a new line here is one the page shows (code, an address).
      text.split("\n").forEach((part, i) => {
        if (i) turn();
        if (part) out.push(run(part, s, node, root));
      });
    };
    if (nodes[0] === root.firstChild) ornament(root, "::before");
    nodes.forEach(visit);
    if (nodes[nodes.length - 1] === root.lastChild) ornament(root, "::after");
    while (out[out.length - 1]?.br) out.pop(); // a last break adds no line on the page
    const last = out[out.length - 1];
    if (last) last.text = last.text.trimEnd();
    return out.filter((r) => r.br || r.text !== "");
  };

  return { hex, paint, over, faded, ground, edges, px, css, inline, runsOf };
}
