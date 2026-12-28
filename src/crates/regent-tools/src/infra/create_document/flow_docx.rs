//! A page the model designed in HTML, as the browser laid it out → an editable Word
//! file: real paragraphs, runs, bullets, links and tables, with headings in the
//! navigation pane. Side-by-side parts and framed boxes become borderless tables, which
//! is how people build a two-column résumé by hand.

use super::flow_model::{Block, Cell, Grid, Measured, Text};
use super::flow_parts::{
    cell_edges, fill, level, paragraph_edges, picture, placed, run, spacer, tw, utw,
};
use docx_rs::{
    AbstractNumbering, AlignmentType, Docx, Hyperlink, HyperlinkType, IndentLevel, Level,
    LineSpacing, LineSpacingType, Numbering, NumberingId, PageMargin, Paragraph, SpecialIndentType,
    Table, TableBorders, TableCell, TableCellMargins, TableLayoutType, TableRow, WidthType,
};
use std::io::Cursor;

/// docx-rs writes a numbering of its own as number 1.
const FIRST_LIST: usize = 2;

pub(super) fn build(layout: &[u8]) -> Result<Vec<u8>, String> {
    let measured: Measured = serde_json::from_slice(layout)
        .map_err(|error| format!("the measured layout is not readable: {error}"))?;
    let [top, right, bottom, left] = measured.paper.margins.map(tw);
    let margin = PageMargin::new();
    let mut docx = Docx::new()
        .page_size(utw(measured.paper.w), utw(measured.paper.h))
        .page_margin(margin.top(top).right(right).bottom(bottom).left(left));
    let mut writer = Writer::default();
    for part in measured.pages.iter().flat_map(|p| writer.blocks(&p.blocks)) {
        docx = match part {
            Part::P(p) => docx.add_paragraph(*p),
            Part::T(t) => docx.add_table(*t),
        };
    }
    for (id, level) in (FIRST_LIST..).zip(writer.lists) {
        docx = docx
            .add_abstract_numbering(AbstractNumbering::new(id).add_level(level))
            .add_numbering(Numbering::new(id, id));
    }
    let mut package = docx.build();
    let page = measured.pages.first().map(|p| p.background.as_str());
    if let Some(color) = page.filter(|c| *c != "FFFFFF" && c.chars().all(|c| c.is_ascii_hexdigit()))
    {
        page_color(&mut package, color);
    }
    let mut out = Cursor::new(Vec::new());
    package
        .pack(&mut out)
        .map_err(|error| format!("DOCX pack failed: {error}"))?;
    Ok(out.into_inner())
}

/// docx-rs has no page colour, so its two tags go into the finished parts.
fn page_color(package: &mut docx_rs::XMLDocx, color: &str) {
    let put = |part: &mut Vec<u8>, before: &str, tag: String| {
        let xml = String::from_utf8_lossy(part).into_owned();
        *part = xml
            .replacen(before, &format!("{tag}{before}"), 1)
            .into_bytes();
    };
    let tag = format!("<w:background w:color=\"{color}\" />");
    put(&mut package.document, "<w:body>", tag);
    let show = "<w:displayBackgroundShape />".to_owned();
    put(&mut package.settings, "<w:defaultTabStop", show);
}

enum Part {
    P(Box<Paragraph>),
    T(Box<Table>),
}

#[derive(Default)]
struct Writer {
    /// One numbering per list look, in the order they were met.
    lists: Vec<Level>,
    /// (the page's own list number, or 0 with the look of its bullet) → index in `lists`.
    seen: Vec<(usize, String)>,
}

impl Writer {
    fn blocks(&mut self, blocks: &[Block]) -> Vec<Part> {
        let mut parts = Vec::new();
        for block in blocks {
            match block {
                Block::Text(t) => parts.push(Part::P(Box::new(self.paragraph(t)))),
                Block::Image(i) => parts.extend(picture(i).map(|p| Part::P(Box::new(p)))),
                Block::Table(g) => {
                    // A table has no gap of its own, and Word joins two that touch.
                    let touching = matches!(parts.last(), Some(Part::T(_)));
                    if g.place.before > 1.0 || g.place.page_break || touching {
                        let gap = spacer(g.place.before).page_break_before(g.place.page_break);
                        parts.push(Part::P(Box::new(gap)));
                    }
                    parts.push(Part::T(Box::new(self.table(g))));
                }
                Block::Other => {}
            }
        }
        parts
    }

    fn paragraph(&mut self, t: &Text) -> Paragraph {
        let mut p = placed(&t.place).align(match t.align.as_str() {
            "center" => AlignmentType::Center,
            "right" => AlignmentType::Right,
            "justify" => AlignmentType::Both,
            _ => AlignmentType::Left,
        });
        // Exact keeps the design's own height, but a tight display line would lose the
        // tops of its letters.
        let size = t.runs.iter().map(|r| r.size).fold(0.0, f64::max);
        let rule = if t.line_height < size * 1.2 {
            LineSpacingType::AtLeast
        } else {
            LineSpacingType::Exact
        };
        let spacing = LineSpacing::new().before(utw(t.place.before));
        p = p.line_spacing(spacing.line(tw(t.line_height)).line_rule(rule));
        let heading = t
            .tag
            .strip_prefix('h')
            .and_then(|n| n.parse::<usize>().ok());
        if let Some(level) = heading {
            p = p.outline_lvl(level.saturating_sub(1)).keep_next(true); // navigation pane
        }
        // A single line keeps its room: Word's letters are a hair wider than Chromium's.
        // Text set to the right or the middle needs its margin to stay where it was.
        let tight = t.lines > 1 || t.align != "left";
        let right = if tight { t.place.right } else { 0.0 };
        let mut hang = 0.0;
        if let Some(list) = &t.list {
            let known = match (list.id, t.runs.first()) {
                (0, Some(r)) => (
                    0,
                    format!("{}{}{}{}", list.style, list.color, r.font, r.size),
                ),
                (id, _) => (id, String::new()),
            };
            let id = self
                .seen
                .iter()
                .position(|s| *s == known)
                .unwrap_or_else(|| {
                    self.seen.push(known);
                    self.lists.push(level(list, t.runs.first()));
                    self.lists.len() - 1
                });
            p = p.numbering(NumberingId::new(id + FIRST_LIST), IndentLevel::new(0));
            hang = if list.id == 0 { size * 1.1 } else { size * 1.6 };
        }
        let hanging = (hang > 0.0).then(|| SpecialIndentType::Hanging(tw(hang)));
        let left = tw(t.place.left.max(hang));
        p = p.indent(Some(left), hanging, Some(tw(right.max(0.0))), None);
        if let Some(color) = &t.shade {
            p.property = p.property.shading(fill(color));
        }
        if t.edges.iter().any(Option::is_some) {
            p.property = p.property.set_borders(paragraph_edges(&t.edges));
        }
        t.runs.iter().fold(p, |p, r| match &r.link {
            Some(url) => {
                p.add_hyperlink(Hyperlink::new(url, HyperlinkType::External).add_run(run(r)))
            }
            None => p.add_run(run(r)),
        })
    }

    fn table(&mut self, g: &Grid) -> Table {
        let rows = g.rows.iter().map(|cells| {
            let mut column = 0;
            let cells = cells.iter().map(|c| {
                let span = c.span.max(1);
                let width: f64 = g.widths.iter().skip(column).take(span).sum();
                column += span;
                self.cell(c, width)
            });
            TableRow::new(cells.collect()).cant_split()
        });
        let rows = rows.collect();
        let total: f64 = g.widths.iter().sum();
        Table::new(rows)
            .set_grid(g.widths.iter().map(|w| utw(*w) as usize).collect())
            .layout(TableLayoutType::Fixed)
            .width(utw(total) as usize, WidthType::Dxa)
            .indent(tw(g.place.left))
            .margins(TableCellMargins::new().margin(0, 0, 0, 0))
            .set_borders(TableBorders::with_empty())
    }

    fn cell(&mut self, c: &Cell, width: f64) -> TableCell {
        let mut cell = TableCell::new()
            .width(utw(width) as usize, WidthType::Dxa)
            .set_borders(cell_edges(&c.edges));
        if c.span > 1 {
            cell = cell.grid_span(c.span);
        }
        if let Some(color) = &c.shade {
            cell = cell.shading(fill(color));
        }
        let mut parts = self.blocks(&c.blocks);
        // Word wants a paragraph last; it also holds the room under the last block.
        if c.after > 1.0 || !matches!(parts.last(), Some(Part::P(_))) {
            parts.push(Part::P(Box::new(spacer(c.after))));
        }
        parts.into_iter().fold(cell, |cell, part| match part {
            Part::P(p) => cell.add_paragraph(*p),
            Part::T(t) => cell.add_table(*t),
        })
    }
}

#[cfg(test)]
#[path = "tests/flow_docx.rs"]
mod tests;
