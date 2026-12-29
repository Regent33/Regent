// The layout the browser measured, handed to the Office writers. Chromium lays the
// model's HTML + CSS out once; pageScript.ts walks the result and emits this list.
// PowerPoint places every block at its measured box. Word (`flow_model.rs`) reads the
// same list as a flow. Lengths are CSS px (96 per inch); colours are 6-hex, no '#'.

import type { ChartSpec } from "./types.ts";

/** PowerPoint measures each `section.slide`; Word measures the whole body. */
export type Mode = "slides" | "flow";

export interface Measured {
  /** Word only: the paper, from `@page`, with the body's own padding added to its margins. */
  readonly paper: Paper | null;
  readonly pages: readonly MeasuredPage[];
}

export interface Paper {
  readonly w: number;
  readonly h: number;
  /** top, right, bottom, left */
  readonly margins: readonly number[];
}

/** One slide in slides mode, or the whole document in flow mode. */
export interface MeasuredPage {
  readonly background: string;
  readonly notes: string;
  readonly blocks: readonly Block[];
}

export type Block = BoxBlock | TextBlock | ImageBlock | ChartBlock | TableBlock;

export interface Rect {
  readonly x: number;
  readonly y: number;
  readonly w: number;
  readonly h: number;
}

/** What flow blocks add to their box: the gap above, and how far each side sits from
 * the column (or cell) they are in. Computed from the boxes, so margins that collapse
 * in CSS come out as the one gap the eye sees. */
export interface Placed extends Rect {
  before: number;
  left: number;
  right: number;
  pageBreak: boolean;
  /** Slides only: the painting order. */
  z: number;
}

export interface Line {
  readonly color: string;
  readonly width: number;
}

export interface Paint {
  readonly color: string;
  /** 0–1 */
  readonly alpha: number;
}

/** Decoration: a filled or bordered shape (slides only). */
export interface BoxBlock extends Placed {
  readonly kind: "box";
  readonly fill: Paint | null;
  readonly line: Line | null;
  readonly radius: number;
}

export interface Run {
  text: string;
  readonly font: string;
  readonly size: number;
  readonly bold: boolean;
  readonly italic: boolean;
  readonly underline: boolean;
  readonly strike: boolean;
  /** Raised or lowered (x², H₂O). `size` is the line's own: Office shrinks it itself. */
  readonly shift: "super" | "sub" | null;
  readonly color: string;
  /** Slides only: how solid the text is, 0–1. Word gets it mixed into `color`. */
  readonly alpha: number;
  readonly spacing: number;
  readonly highlight: string | null;
  readonly link: string | null;
  readonly br: boolean;
}

export interface TextBlock extends Placed {
  readonly kind: "text";
  readonly tag: string;
  readonly runs: readonly Run[];
  readonly align: "left" | "center" | "right" | "justify";
  readonly lineHeight: number;
  readonly lines: number;
  /** Flow only: the field it sits on, and the lines drawn around it. */
  readonly shade: string | null;
  readonly edges: Edges;
  readonly list: ListMark | null;
}

/** top, right, bottom, left */
export type Edges = readonly (Line | null)[];

export interface ListMark {
  /** One number per `<ol>`, so each counts on its own; 0 for bullets. */
  readonly id: number;
  /** `list-style-type` of an `<ol>`: decimal, lower-alpha, upper-roman… */
  readonly style: string;
  readonly index: number;
  readonly color: string;
}

export interface ImageBlock extends Placed {
  readonly kind: "image";
  /** A PNG or JPEG data: URI, already cropped and scaled the way the page shows it. */
  src: string;
  readonly alt: string;
}

/** `<div data-chart='{"kind":"bar","series":[…]}'>`: a native PowerPoint chart. */
export interface ChartBlock extends Placed {
  readonly kind: "chart";
  /** The element's CSS `color`: how the model's design reaches the series. */
  readonly color: string;
  /** The text colour around it, and what it sits on. */
  readonly ink: string;
  readonly ground: string;
  readonly spec: ChartSpec;
}

/** Flow only (on slides, cells are boxes + text): a real `<table>`, the side-by-side
 * children of a flex/grid container, or one framed box. The last two become borderless
 * Word tables, which is how people build two-column résumés by hand. */
export interface TableBlock extends Placed {
  readonly kind: "table";
  readonly widths: readonly number[];
  readonly rows: readonly (readonly TableCell[])[];
}

export interface TableCell {
  readonly blocks: readonly Block[];
  readonly shade: string | null;
  readonly span: number;
  readonly edges: Edges;
  /** Room under the last block. */
  readonly after: number;
}
