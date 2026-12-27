//! The layout the browser measured for a Word document: the Rust half of
//! `runtime/measured.ts` in the CLI. Lengths are CSS px (96 per inch); colours are
//! 6-hex without '#'.

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(super) struct Measured {
    pub paper: Paper,
    pub pages: Vec<Page>,
}

#[derive(Debug, Deserialize)]
pub(super) struct Paper {
    pub w: f64,
    pub h: f64,
    /// top, right, bottom, left
    pub margins: [f64; 4],
}

#[derive(Debug, Deserialize)]
pub(super) struct Page {
    pub background: String,
    pub blocks: Vec<Block>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
// Nearly every block is text, so a box would only add an allocation to each.
#[allow(clippy::large_enum_variant)]
pub(super) enum Block {
    Text(Text),
    Image(Image),
    Table(Grid),
    /// Shapes and charts belong to slides; the Word page never holds one.
    #[serde(other)]
    Other,
}

/// Where a block sits: the gap above it, and how far each side is from its column or
/// cell. A negative side bleeds past it.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Place {
    pub before: f64,
    pub left: f64,
    pub right: f64,
    pub page_break: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Text {
    #[serde(flatten)]
    pub place: Place,
    pub tag: String,
    pub runs: Vec<TextRun>,
    pub align: String,
    pub line_height: f64,
    pub lines: u32,
    pub shade: Option<String>,
    pub edges: Edges,
    pub list: Option<ListMark>,
}

/// top, right, bottom, left
pub(super) type Edges = [Option<Line>; 4];

#[derive(Debug, Deserialize)]
pub(super) struct Line {
    pub color: String,
    pub width: f64,
}

#[derive(Debug, Deserialize)]
pub(super) struct TextRun {
    pub text: String,
    pub font: String,
    pub size: f64,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    /// "super" | "sub"
    pub shift: Option<String>,
    pub color: String,
    pub spacing: f64,
    pub highlight: Option<String>,
    pub link: Option<String>,
    pub br: bool,
}

#[derive(Debug, Deserialize)]
pub(super) struct ListMark {
    /// One number per `<ol>`, so each counts on its own; 0 for bullets.
    pub id: usize,
    /// `list-style-type`: decimal, lower-alpha, upper-roman…
    pub style: String,
    pub index: usize,
    pub color: String,
}

#[derive(Debug, Deserialize)]
pub(super) struct Image {
    #[serde(flatten)]
    pub place: Place,
    pub w: f64,
    pub h: f64,
    /// A PNG or JPEG data: URI, or empty when the page could not draw it.
    pub src: String,
}

/// A real table, the side-by-side parts of a layout, or one framed box.
#[derive(Debug, Deserialize)]
pub(super) struct Grid {
    #[serde(flatten)]
    pub place: Place,
    pub widths: Vec<f64>,
    pub rows: Vec<Vec<Cell>>,
}

#[derive(Debug, Deserialize)]
pub(super) struct Cell {
    pub blocks: Vec<Block>,
    pub shade: Option<String>,
    pub span: usize,
    pub edges: Edges,
    /// Room under the last block.
    pub after: f64,
}
