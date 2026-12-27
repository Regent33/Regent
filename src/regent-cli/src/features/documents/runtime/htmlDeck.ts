// Slides the model designed in HTML → an editable PowerPoint. Every block lands at the
// box Chromium gave it: fills and borders as native shapes, text as native text boxes
// (runs keep font, size, weight, colour), charts as native charts. No slide is a
// picture, so the deck stays editable in PowerPoint.

import { err, failure, ok, type Result } from "@shared/kernel/result.ts";
import pptxgen from "pptxgenjs";
import { measure } from "./measure.ts";
import type { Block, BoxBlock, ChartBlock, Measured, Run, TextBlock } from "./measured.ts";
import type { Pptx, Slide } from "./slideBlocks.ts";
import type { Authored } from "./types.ts";

const IN = 96; // CSS px per inch: the slide canvas is 1280x720 = 13.333x7.5in
const PT = 0.75; // CSS px → points

export async function buildHtmlDeck(doc: Authored): Promise<Result<Uint8Array>> {
  const measured = await measure(doc, "slides");
  if (!measured.ok) return measured;
  if (measured.value.pages.length === 0)
    return err(failure("no-slides", 'the HTML has no `<section class="slide">`'));
  return writeDeck(measured.value);
}

export async function writeDeck(measured: Measured): Promise<Result<Uint8Array>> {
  try {
    const pptx = new pptxgen();
    pptx.defineLayout({ name: "REGENT_16x9", width: 1280 / IN, height: 720 / IN });
    pptx.layout = "REGENT_16x9";
    for (const page of measured.pages) {
      const slide = pptx.addSlide();
      slide.background = { color: page.background };
      for (const block of page.blocks) place(pptx, slide, block);
      if (page.notes) slide.addNotes(page.notes);
    }
    const buffer = (await pptx.write({ outputType: "nodebuffer" })) as Uint8Array;
    return ok(new Uint8Array(buffer));
  } catch (cause) {
    return err(failure("pptx-build-failed", "PptxGenJS deck build failed", cause));
  }
}

function place(pptx: Pptx, s: Slide, b: Block): void {
  const box = { x: b.x / IN, y: b.y / IN, w: b.w / IN, h: b.h / IN };
  if (b.kind === "box") shape(pptx, s, b, box);
  else if (b.kind === "text") text(s, b);
  else if (b.kind === "chart") chart(pptx, s, b, box);
  else if (b.kind === "image" && b.src)
    s.addImage({ ...box, data: b.src.replace(/^data:/, ""), altText: b.alt });
}

type Box = Record<"x" | "y" | "w" | "h", number>;

function shape(pptx: Pptx, s: Slide, b: BoxBlock, box: Box): void {
  const short = Math.min(b.w, b.h);
  const round = b.radius >= short / 2 - 0.5;
  const kind =
    round && Math.abs(b.w - b.h) < 1
      ? pptx.ShapeType.ellipse
      : b.radius > 0
        ? pptx.ShapeType.roundRect
        : pptx.ShapeType.rect;
  s.addShape(kind, {
    ...box,
    fill: b.fill
      ? { color: b.fill.color, transparency: Math.round((1 - b.fill.alpha) * 100) }
      : { type: "none" },
    line: b.line ? { color: b.line.color, width: b.line.width * PT } : { type: "none" },
    ...(kind === pptx.ShapeType.roundRect
      ? { rectRadius: Math.min(b.radius, short / 2) / IN }
      : {}),
  });
}

function chart(pptx: Pptx, s: Slide, b: ChartBlock, box: Box): void {
  const { kind, series } = b.spec;
  const type =
    kind === "line"
      ? pptx.ChartType.line
      : kind === "pie"
        ? pptx.ChartType.pie
        : pptx.ChartType.bar;
  const data = series.map((one) => ({
    name: one.name,
    labels: [...one.labels],
    values: [...one.values],
  }));
  const count = kind === "pie" ? (series[0]?.values.length ?? 1) : series.length;
  s.addChart(type, data, {
    ...box,
    chartColors: Array.from({ length: count }, (_, i) => tint(b, i, count)),
    showLegend: count > 1,
    legendPos: kind === "pie" ? "r" : "t",
    legendFontSize: 12,
    showValue: kind === "bar" && count === 1,
    showPercent: kind === "pie",
    ...(kind === "pie" ? { dataLabelPosition: "outEnd" as const } : {}),
    dataLabelColor: b.ink,
    catAxisLabelColor: b.ink,
    valAxisLabelColor: b.ink,
    legendColor: b.ink,
    valGridLine: { style: "none" },
    valAxisHidden: kind === "bar" && count === 1,
  });
}

/** Shades of one colour, fading into what the chart sits on: the steps of pageCharts.ts. */
function tint(b: ChartBlock, i: number, of: number): string {
  const keep = of < 2 ? 1 : 1 - (0.6 * i) / (of - 1);
  const part = (hex: string, at: number) => Number.parseInt(hex.slice(at, at + 2), 16);
  return [0, 2, 4]
    .map((at) => Math.round(part(b.color, at) * keep + part(b.ground, at) * (1 - keep)))
    .map((value) => value.toString(16).padStart(2, "0"))
    .join("")
    .toUpperCase();
}

function text(s: Slide, b: TextBlock): void {
  const lead = b.runs.find((r) => !r.br);
  if (!lead) return;
  const runs: pptxgen.TextProps[] = [];
  for (const r of b.runs) {
    const prev = runs[runs.length - 1];
    if (r.br) {
      if (prev) prev.options = { ...prev.options, breakLine: true };
    } else runs.push({ text: r.text, options: style(r) });
  }
  // A real bullet on the first run: a wrapped second line hangs under the first.
  const gutter = b.list ? lead.size * (b.list.id ? 1.7 : 1.25) : 0;
  const head = runs[0];
  if (b.list && head)
    head.options = {
      ...head.options,
      bullet: b.list.id
        ? { type: "number", numberStartAt: b.list.index, indent: gutter * PT }
        : { characterCode: "2022", indent: gutter * PT },
    };
  // PowerPoint's letters are a hair wider than Chromium's: one line never wraps, and
  // more lines get room to wrap where the browser did.
  const slack = b.lines > 1 ? b.w * 0.03 + 4 : 0;
  const shift = b.align === "center" ? slack / 2 : b.align === "right" ? slack : 0;
  s.addText(runs, {
    x: (b.x - gutter - shift) / IN,
    y: b.y / IN,
    w: (b.w + gutter + slack) / IN,
    h: b.h / IN,
    margin: 0,
    align: b.align,
    fit: "none",
    // CSS centres a line in its height, exact spacing sits it low: one line is centred.
    ...(b.lines > 1
      ? { wrap: true, valign: "top", lineSpacing: b.lineHeight * PT }
      : { wrap: false, valign: "middle" }),
    paraSpaceBefore: 0,
    paraSpaceAfter: 0,
  });
}

function style(r: Run): pptxgen.TextPropsOptions {
  return {
    fontFace: r.font,
    fontSize: Math.round(r.size * PT * 10) / 10,
    bold: r.bold,
    italic: r.italic,
    color: r.color,
    ...(r.alpha < 1 ? { transparency: Math.round((1 - r.alpha) * 100) } : {}),
    ...(r.underline ? { underline: { style: "sng" } } : {}),
    ...(r.strike ? { strike: "sngStrike" } : {}),
    ...(r.shift === "super" ? { superscript: true } : {}),
    ...(r.shift === "sub" ? { subscript: true } : {}),
    ...(r.spacing ? { charSpacing: r.spacing * PT } : {}),
    ...(r.highlight ? { highlight: r.highlight } : {}),
    ...(r.link ? { hyperlink: { url: r.link } } : {}),
  };
}
