// Runs INSIDE the locked page, like pageSanitize.ts. Draws every
// `<div data-chart='{"kind":"bar","series":[…]}'>` as SVG, for PDF, previews and
// Word. PowerPoint gets a native chart instead (htmlDeck.ts). The first series takes
// the element's CSS `color`; the next ones are lighter shades of it.
import type { ChartSpec } from "./types.ts";

export function drawCharts(): void {
  for (const el of document.querySelectorAll<HTMLElement>("[data-chart]")) {
    let spec: ChartSpec;
    try {
      spec = JSON.parse(el.dataset.chart ?? "") as ChartSpec;
      if (!spec.series[0]?.values.length) continue;
    } catch {
      continue; // a broken chart leaves an empty box, never a broken document
    }
    const W = el.clientWidth || 480;
    const H = Math.max(el.clientHeight, 120) === 120 ? Math.round(W * 0.5) : el.clientHeight;
    const text = getComputedStyle(el.parentElement ?? el).color;
    const make = (
      parent: Element,
      tag: string,
      set: Record<string, string | number>,
      label = "",
    ) => {
      const node = document.createElementNS("http://www.w3.org/2000/svg", tag);
      for (const [name, value] of Object.entries(set)) node.setAttribute(name, String(value));
      if (label) node.textContent = label;
      parent.appendChild(node);
      return node;
    };
    const size = Math.max(10, Math.min(16, W / 34));
    const svg = make(el, "svg", {
      viewBox: `0 0 ${W} ${H}`,
      width: W,
      height: H,
      "font-size": size,
    });
    const write = (x: number, y: number, label: string, anchor = "middle") =>
      make(svg, "text", { x, y, fill: text, "text-anchor": anchor }, label);
    const shade = (i: number, of: number) => ({
      fill: "currentColor",
      "fill-opacity": of < 2 ? 1 : 1 - (0.6 * i) / (of - 1),
    });
    const show = (v: number) => v.toLocaleString("en-US", { maximumFractionDigits: 2 });
    const labels = spec.series[0].labels;

    if (spec.kind === "pie") {
      const values = spec.series[0].values.map((v) => Math.max(0, v));
      const total = values.reduce((a, b) => a + b, 0) || 1;
      const r = H / 2 - 4;
      let turn = -Math.PI / 2;
      values.forEach((v, i) => {
        const end = turn + Math.min(v / total, 0.9999) * 2 * Math.PI;
        const at = (a: number) => `${r + 4 + r * Math.cos(a)} ${H / 2 + r * Math.sin(a)}`;
        const big = end - turn > Math.PI ? 1 : 0;
        make(svg, "path", {
          d: `M${r + 4} ${H / 2}L${at(turn)}A${r} ${r} 0 ${big} 1 ${at(end)}Z`,
          ...shade(i, values.length),
        });
        const y = H / 2 + (i - (values.length - 1) / 2) * size * 1.7;
        const x = 2 * r + 28;
        make(svg, "rect", {
          x,
          y: y - size * 0.8,
          width: size,
          height: size,
          ...shade(i, values.length),
        });
        write(x + size * 1.5, y, `${labels[i] ?? ""}  ${Math.round((v / total) * 100)}%`, "start");
        turn = end;
      });
      continue;
    }

    const legend = spec.series.length > 1 ? size * 2 : 0;
    const [left, top, bottom] = [8, legend + size * 1.8, H - size * 2];
    const all = spec.series.flatMap((s) => [...s.values]);
    const [low, high] = [Math.min(0, ...all), Math.max(0, ...all)];
    const y = (v: number) => bottom - ((v - low) / (high - low || 1)) * (bottom - top);
    const step = (W - 2 * left) / Math.max(1, labels.length);
    make(svg, "line", {
      x1: left,
      x2: W - left,
      y1: y(0),
      y2: y(0),
      stroke: text,
      "stroke-opacity": 0.4,
    });
    labels.forEach((label, i) => {
      write(left + step * (i + 0.5), H - size * 0.6, label);
    });
    spec.series.forEach((series, k) => {
      const look = shade(k, spec.series.length);
      const bar = (step * 0.7) / spec.series.length;
      const points = series.values.map((v, i) => [left + step * (i + 0.5), y(v)] as const);
      if (spec.kind === "line")
        make(svg, "polyline", {
          points: points.map((p) => p.join(",")).join(" "),
          fill: "none",
          stroke: "currentColor",
          "stroke-opacity": look["fill-opacity"],
          "stroke-width": 2.5,
        });
      points.forEach(([cx, cy], i) => {
        const x = left + step * i + step * 0.15 + bar * k;
        if (spec.kind === "line") make(svg, "circle", { cx, cy, r: 3.5, ...look });
        else
          make(svg, "rect", {
            x: x + bar * 0.05,
            y: Math.min(cy, y(0)),
            width: bar * 0.9,
            height: Math.abs(y(0) - cy),
            ...look,
          });
        if (spec.series.length === 1) write(cx, cy - size * 0.5, show(series.values[i] ?? 0));
      });
      if (legend) {
        const x = left + (k * (W - 2 * left)) / spec.series.length;
        make(svg, "rect", { x, y: 2, width: size, height: size, ...look });
        write(x + size * 1.5, 2 + size * 0.85, series.name, "start");
      }
    });
  }
}
