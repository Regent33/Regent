// Strict wire protocol between the Rust `create_document` executor and this
// renderer sidecar. Exactly one JSON job arrives on stdin; exactly one JSON
// result leaves on stdout. Binary output (PDF/PPTX bytes) crosses the boundary
// base64-encoded — nothing else is ever written to stdout.

export type RenderJob = PdfJob | PptxJob | PreviewJob | MeasureJob;

/** A document as the model or a template wrote it: its markup, extra CSS, and the
 * pictures it names (`<img src="hero">` → `images.hero`, a data: URI). Always
 * rendered inside the locked page (lockdown.ts). */
export interface Authored {
  readonly html: string;
  readonly css?: string;
  readonly images?: Readonly<Record<string, string>>;
}

/** Screenshot HTML to a PNG for the vision feedback loop. Headless/background —
 * the document's own HTML, so the preview is faithful to it. */
export interface PreviewJob extends Authored {
  readonly kind: "preview";
  readonly width?: number;
  readonly height?: number;
}

/** Print HTML to a PDF via headless Chromium: the Rust side's report template, or
 * a document the model designed itself. */
export interface PdfJob extends Authored {
  readonly kind: "pdf";
  readonly page?: PageOptions;
}

export interface PageOptions {
  readonly landscape?: boolean;
}

/** Build an editable PowerPoint via PptxGenJS: from a themed, multi-layout deck spec,
 * or from slides the model designed in HTML (`<section class="slide">` each). */
export type PptxJob = { readonly kind: "pptx" } & (
  | { readonly deck: DeckSpec; readonly html?: undefined }
  | Authored
);

/** Lay a document out and give the measured layout back as JSON (`Measured`), for the
 * Word writer on the Rust side. */
export interface MeasureJob extends Authored {
  readonly kind: "measure";
}

export interface DeckSpec {
  readonly theme: DeckTheme;
  readonly slides: readonly DeckSlide[];
}

/** A palette + font pairing. Hex colors carry no leading '#'. Different themes
 * per deck are the whole point — they end "every deck looks identical". */
export interface DeckTheme {
  readonly background: string;
  readonly text: string;
  readonly accent: string;
  readonly muted: string;
  readonly coverBackground: string;
  readonly coverText: string;
  readonly titleFont: string;
  readonly bodyFont: string;
}

export type SlideLayout = "cover" | "content" | "section" | "split" | "chart" | "grid" | "blank";

export interface DeckSlide {
  readonly layout: SlideLayout;
  readonly title?: string;
  readonly subtitle?: string;
  readonly bullets?: readonly string[];
  readonly notes?: string;
  /** PNG bytes, base64 (no data: prefix). The Rust hydrator normalizes to PNG. */
  readonly imageBase64?: string;
  readonly chart?: ChartSpec;
  readonly table?: TableSpec;
  /** Model-placed elements, rendered after the layout — the deck equivalent of
   * the PDF's authored-HTML escape hatch. With `layout: "blank"` the model owns
   * the whole slide; with any other layout these decorate on top of it. */
  readonly elements?: readonly SlideElement[];
}

/** Geometry is inches on the 13.33×7.5 slide PptxGenJS is configured with. */
export interface SlideElement {
  readonly kind: "text" | "shape" | "image";
  readonly x: number;
  readonly y: number;
  readonly w: number;
  readonly h: number;
  readonly text?: string;
  readonly fontSize?: number;
  readonly fontFace?: string;
  readonly color?: string;
  readonly bold?: boolean;
  readonly italic?: boolean;
  readonly align?: "left" | "center" | "right";
  readonly valign?: "top" | "middle" | "bottom";
  /** Shape fill / image source. */
  readonly fill?: string;
  readonly line?: string;
  /** Kept for decks written before shapes had names: `rounded: true` still
   * means a rounded rectangle when no `shape` is given. */
  readonly rounded?: boolean;
  readonly imageBase64?: string;
  /** Which shape to draw — "circle", "arrow", "star", "callout"… See
   * `slideElements.ts` for the full set. Unknown names fall back to a
   * rectangle. */
  readonly shape?: string;
  /** Degrees clockwise. Applies to text, shapes and images alike. */
  readonly rotate?: number;
  /** Fill transparency, 0–100. A tinted panel behind text is the usual use. */
  readonly transparency?: number;
  readonly lineWidth?: number;
  readonly dashed?: boolean;
}

/** A real PowerPoint table. Rows arrive already padded to a rectangle by the
 * Rust side, so the renderer never has to reason about ragged input. */
export interface TableSpec {
  readonly headers?: readonly string[];
  readonly rows: readonly (readonly string[])[];
  readonly caption?: string | null;
}

export type ChartKind = "bar" | "line" | "pie";

export interface ChartSpec {
  readonly kind: ChartKind;
  readonly series: readonly ChartSeries[];
}

export interface ChartSeries {
  readonly name: string;
  readonly labels: readonly string[];
  readonly values: readonly number[];
}

export type RenderResult =
  | { readonly ok: true; readonly bytes: string }
  | { readonly ok: false; readonly error: RenderError };

export interface RenderError {
  readonly kind: string;
  readonly message: string;
}
