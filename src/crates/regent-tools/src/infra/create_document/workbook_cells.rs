//! What goes in a cell: a named style as an Excel format, and a value as the kind Excel
//! would have stored. `workbook_build` lays them out.

use super::workbook::{Res, Style, Workbook, color, formula};
use rust_xlsxwriter::{ExcelDateTime, Format, FormatAlign, FormatBorder, Formula, Worksheet};
use serde_json::Value;
use std::collections::BTreeMap;

pub(super) fn text(error: impl ToString) -> String {
    error.to_string()
}

fn format(s: &Style) -> Res<Format> {
    let mut f = Format::new();
    if s.bold {
        f = f.set_bold();
    }
    if s.italic {
        f = f.set_italic();
    }
    if s.wrap {
        f = f.set_text_wrap();
    }
    if let Some(size) = s.size {
        f = f.set_font_size(size);
    }
    if let Some(font) = &s.font {
        f = f.set_font_name(font);
    }
    if let Some(ink) = &s.color {
        f = f.set_font_color(color(ink)?);
    }
    if let Some(fill) = &s.fill {
        f = f.set_background_color(color(fill)?);
    }
    if let Some(num) = &s.num {
        f = f.set_num_format(num);
    }
    f = match s.border.as_deref() {
        None | Some("none") => f,
        Some("medium") => f.set_border(FormatBorder::Medium),
        Some("thick") => f.set_border(FormatBorder::Thick),
        Some(_) => f.set_border(FormatBorder::Thin),
    };
    if let Some(line) = &s.border_color {
        f = f.set_border_color(color(line)?);
    }
    f = match s.valign.as_deref() {
        Some("top") => f.set_align(FormatAlign::Top),
        Some("middle" | "center") => f.set_align(FormatAlign::VerticalCenter),
        _ => f,
    };
    Ok(match s.align.as_deref() {
        Some("center") => f.set_align(FormatAlign::Center),
        Some("right") => f.set_align(FormatAlign::Right),
        Some("left") => f.set_align(FormatAlign::Left),
        _ => f,
    })
}

/// A named style ready to use, and whether it shows dates.
pub(super) type Look = (Format, bool);
pub(super) type Styles = BTreeMap<String, Look>;

pub(super) fn styles(book: &Workbook) -> Res<Styles> {
    let made = book.styles.iter().map(|(name, style)| {
        let format = format(style).map_err(|e| format!("style '{name}': {e}"))?;
        let dates = style
            .num
            .as_deref()
            .is_some_and(|n| n.contains("yy") || n.contains('d'));
        Ok((name.clone(), (format, dates)))
    });
    made.collect()
}

pub(super) fn look(styles: &Styles, name: Option<&String>) -> Res<Look> {
    let Some(name) = name else {
        return Ok(Look::default());
    };
    styles.get(name).cloned().ok_or_else(|| {
        let known: Vec<&str> = styles.keys().map(String::as_str).collect();
        format!(
            "no style '{name}' in `styles` (there are: {})",
            known.join(", ")
        )
    })
}

/// One cell: a formula when it starts with `=`, a real date when it reads like one and
/// its style shows dates, and otherwise what it is.
pub(super) fn write(ws: &mut Worksheet, (r, c): (u32, u16), v: &Value, (f, dates): &Look) -> Res {
    let out = match v {
        Value::Number(n) => ws.write_number_with_format(r, c, n.as_f64().unwrap_or(0.0), f),
        Value::Bool(b) => ws.write_boolean_with_format(r, c, *b, f),
        Value::String(s) if s.starts_with('=') => {
            ws.write_formula_with_format(r, c, Formula::new(formula(s)?), f)
        }
        Value::String(s) => match ExcelDateTime::parse_from_str(s) {
            Ok(date) if *dates && s.len() >= 10 => ws.write_datetime_with_format(r, c, &date, f),
            _ => ws.write_string_with_format(r, c, s, f),
        },
        _ => ws.write_blank(r, c, f),
    };
    out.map(|_| ()).map_err(text)
}
