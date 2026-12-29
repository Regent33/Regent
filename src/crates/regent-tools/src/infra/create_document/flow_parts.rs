//! The small pieces of a Word page: units, runs, pictures, list marks and borders.
//! `flow_docx` puts them together.

use super::flow_model::{Edges, Image, Line, ListMark, Place, TextRun};
use base64::Engine;
use docx_rs::{
    BorderType, BreakType, Level, LevelJc, LevelText, LineSpacing, LineSpacingType, NumberFormat,
    Paragraph, ParagraphBorder, ParagraphBorderPosition, ParagraphBorders, Pic, Run, RunFonts,
    Shading, ShdType, Start, TableCellBorder, TableCellBorderPosition, TableCellBorders,
    VertAlignType,
};

/// CSS px → twips (1px = 0.75pt = 15 twips). Capped at Word's own 22-inch page limit,
/// so a wild length in the design can't produce a file Word refuses.
pub(super) fn tw(px: f64) -> i32 {
    (px.clamp(-2112.0, 2112.0) * 15.0).round() as i32
}
pub(super) fn utw(px: f64) -> u32 {
    tw(px.max(0.0)).unsigned_abs()
}
/// Border widths are eighths of a point (px × 6); Word draws at most 96 of them.
pub(super) fn eighths(line: &Line) -> usize {
    (line.width * 6.0).round().clamp(2.0, 96.0) as usize
}
pub(super) fn fill(color: &str) -> Shading {
    Shading::new().shd_type(ShdType::Clear).fill(color)
}

pub(super) fn placed(place: &Place) -> Paragraph {
    let p = Paragraph::new();
    if place.page_break {
        p.page_break_before(true)
    } else {
        p
    }
}

/// An empty paragraph exactly `px` high (one point at least: Word allows no less).
pub(super) fn spacer(px: f64) -> Paragraph {
    let exact = LineSpacing::new()
        .line(tw(px).max(20))
        .line_rule(LineSpacingType::Exact);
    Paragraph::new().line_spacing(exact).size(2)
}

pub(super) fn picture(image: &Image) -> Option<Paragraph> {
    let data = image.src.split_once(";base64,")?.1;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(data)
        .ok()?;
    // `Pic::new` panics on bytes it can't read, so they are decoded here first.
    image::load_from_memory(&bytes).ok()?;
    let emu = |px: f64| (px.clamp(1.0, 2112.0) * 9525.0) as u32;
    let pic = Pic::new(&bytes).size(emu(image.w), emu(image.h));
    let spacing = LineSpacing::new().before(utw(image.place.before));
    Some(
        placed(&image.place)
            .line_spacing(spacing)
            .indent(Some(tw(image.place.left)), None, None, None)
            .add_run(Run::new().add_image(pic)),
    )
}

/// How a list counts and marks, from its `list-style-type`. The mark looks like the
/// words beside it.
pub(super) fn level(list: &ListMark, words: Option<&TextRun>) -> Level {
    let (format, text) = match (list.id, list.style.as_str()) {
        (0, "circle") => ("bullet", "◦"),
        (0, "square") => ("bullet", "▪"),
        (0, _) => ("bullet", "•"),
        (_, "lower-alpha" | "lower-latin") => ("lowerLetter", "%1."),
        (_, "upper-alpha" | "upper-latin") => ("upperLetter", "%1."),
        (_, "lower-roman") => ("lowerRoman", "%1."),
        (_, "upper-roman") => ("upperRoman", "%1."),
        _ => ("decimal", "%1."),
    };
    let level = Level::new(
        0,
        Start::new(list.index),
        NumberFormat::new(format),
        LevelText::new(text),
        LevelJc::new("left"),
    )
    .color(&list.color);
    match words {
        Some(words) => level.fonts(fonts(words)).size(half_points(words)),
        None => level,
    }
}

fn fonts(r: &TextRun) -> RunFonts {
    let fonts = RunFonts::new().ascii(&r.font).hi_ansi(&r.font);
    fonts.cs(&r.font).east_asia(&r.font)
}
fn half_points(r: &TextRun) -> usize {
    (r.size * 1.5).round().clamp(2.0, 3276.0) as usize
}

pub(super) fn paragraph_edges(edges: &Edges) -> ParagraphBorders {
    use ParagraphBorderPosition::{Bottom, Left, Right, Top};
    let sides = edges.iter().zip([Top, Right, Bottom, Left]);
    sides.fold(
        ParagraphBorders::with_empty(),
        |all, (line, side)| match line {
            Some(line) => all.set(
                ParagraphBorder::new(side)
                    .val(BorderType::Single)
                    .size(eighths(line))
                    .color(&line.color)
                    .space(2),
            ),
            None => all,
        },
    )
}

pub(super) fn cell_edges(edges: &Edges) -> TableCellBorders {
    use TableCellBorderPosition::{Bottom, Left, Right, Top};
    let sides = edges.iter().zip([Top, Right, Bottom, Left]);
    sides.fold(
        TableCellBorders::with_empty(),
        |all, (line, side)| match line {
            Some(line) => {
                let border = TableCellBorder::new(side).border_type(BorderType::Single);
                all.set(border.size(eighths(line)).color(&line.color))
            }
            None => all,
        },
    )
}

pub(super) fn run(r: &TextRun) -> Run {
    if r.br {
        return Run::new().add_break(BreakType::TextWrapping);
    }
    let mut run = Run::new()
        .add_text(&r.text)
        .fonts(fonts(r))
        .size(half_points(r))
        .color(&r.color);
    if r.bold {
        run = run.bold();
    }
    if r.italic {
        run = run.italic();
    }
    if r.underline {
        run = run.underline("single");
    }
    if r.strike {
        run = run.strike();
    }
    if let Some(shift) = &r.shift {
        let place = if shift == "super" {
            VertAlignType::SuperScript
        } else {
            VertAlignType::SubScript
        };
        run.run_property = run.run_property.vert_align(place);
    }
    if r.spacing != 0.0 {
        run = run.character_spacing(tw(r.spacing));
    }
    if let Some(color) = &r.highlight {
        run = run.shading(fill(color));
    }
    run
}
