// Runs INSIDE the locked page (see lockdown.ts), so it may not use anything from
// this module's scope: `sanitize.toString()` is all that travels.
//
// The browser's own parser reads the markup into a separate, inert document: no
// script runs and nothing loads there. Then every element and attribute that this
// allowlist names is built anew in the real page, and nothing else is.

interface Source {
  readonly html: string;
  readonly css: string;
  readonly images: Readonly<Record<string, string>>;
}

export function sanitize(source: Source): void {
  const words = (text: string) => new Set(text.split(" "));
  const HTML = "http://www.w3.org/1999/xhtml";
  const SVG = "http://www.w3.org/2000/svg";
  const tags = words(
    "a abbr address article aside b bdi bdo blockquote br caption cite code col colgroup dd del " +
      "details dfn div dl dt em figcaption figure footer h1 h2 h3 h4 h5 h6 header hgroup hr i img " +
      "ins kbd li main mark nav ol p pre q rp rt ruby s samp section small span strong style sub " +
      "summary sup table tbody td tfoot th thead time tr u ul var wbr",
  );
  const shapes = words(
    "a circle clipPath defs desc ellipse g image line linearGradient marker mask path pattern " +
      "polygon polyline radialGradient rect stop style svg symbol text textPath title tspan use",
  );
  // Never shown as text: code, embedded pages, and what stands in for them. Any other
  // unknown element is dropped too, but the words inside it stay.
  const gone = words(
    "script iframe object embed template noscript noembed noframes frameset applet audio video " +
      "canvas foreignObject math title textarea select link meta base",
  );
  const htmlAttributes = words(
    "alt class colspan data-chart data-notes datetime dir height id lang open reversed role " +
      "rowspan scope span start style title value width",
  );
  const svgAttributes = words(
    "class clip-path clip-rule clipPathUnits color cx cy d dominant-baseline dx dy fill " +
      "fill-opacity fill-rule font-family font-size font-style font-weight fx fy " +
      "gradientTransform gradientUnits height id lang letter-spacing marker-end marker-mid " +
      "marker-start markerHeight markerUnits markerWidth mask maskContentUnits maskUnits offset " +
      "opacity orient patternContentUnits patternTransform patternUnits points " +
      "preserveAspectRatio r refX refY role rotate rx ry spreadMethod startOffset stop-color " +
      "stop-opacity stroke stroke-dasharray stroke-dashoffset stroke-linecap stroke-linejoin " +
      "stroke-miterlimit stroke-opacity stroke-width style text-anchor textLength transform " +
      "viewBox width x x1 x2 y y1 y2",
  );

  const picture = (value: string) =>
    Object.hasOwn(source.images, value) ? source.images[value] : value;
  /** Where a link or picture may point; null drops the attribute. */
  const target = (el: Element, value: string): string | null => {
    if (el.localName === "img" || el.localName === "image") {
      const src = picture(value.trim()) ?? "";
      return /^data:image\//i.test(src) ? src : null;
    }
    if (value.trim().startsWith("#")) return value.trim();
    if (el.localName !== "a") return null; // svg <use>, gradients: this document only
    try {
      const url = new URL(value); // a relative link would point into a temp folder
      return ["http:", "https:", "mailto:", "tel:"].includes(url.protocol) ? url.href : null;
    } catch {
      return null;
    }
  };
  const attributes = (from: Element, to: Element, allowed: Set<string>) => {
    for (const { localName, name, value } of from.attributes) {
      if (localName === "href" || (localName === "src" && from.localName === "img")) {
        const safe = target(from, value);
        if (safe !== null) to.setAttribute(localName, safe);
      } else if (allowed.has(name) || /^aria-[a-z]+$/.test(name)) to.setAttribute(name, value);
    }
  };
  const copy = (from: Node, to: Node): void => {
    for (const node of from.childNodes) {
      if (node.nodeType === Node.TEXT_NODE) to.appendChild(new Text(node.nodeValue ?? ""));
      if (!(node instanceof Element) || gone.has(node.localName)) continue;
      const svg = node.namespaceURI === SVG;
      if (!(svg ? shapes : tags).has(node.localName)) {
        copy(node, to);
        continue;
      }
      const made = document.createElementNS(svg ? SVG : HTML, node.localName);
      attributes(node, made, svg ? svgAttributes : htmlAttributes);
      if (node.localName === "style") made.textContent = node.textContent;
      else copy(node, made);
      to.appendChild(made);
    }
  };

  const doc = new DOMParser().parseFromString(source.html, "text/html");
  attributes(doc.documentElement, document.documentElement, htmlAttributes);
  attributes(doc.body, document.body, htmlAttributes);
  // Set as text, never parsed as markup, so CSS can't close its own <style>.
  const design = [...doc.head.querySelectorAll("style")].map((s) => s.textContent ?? "");
  for (const text of [...design, source.css]) {
    const style = document.createElement("style");
    style.textContent = text;
    document.head.appendChild(style);
  }
  copy(doc.body, document.body);
}
