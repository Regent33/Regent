//! A workbook the model designed: named styles, cells anywhere, merges, formulas,
//! rules, dropdowns, tables and charts. It is data, one step above Excel's own model,
//! so the model gets the freedom of code and no model code ever runs.
//! `workbook_build` writes it. The shape is taught in the `documents` skill.

use regex::Regex;
use rust_xlsxwriter::{Color, utility::column_name_to_number};
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::LazyLock;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Workbook {
    #[serde(default)]
    pub styles: BTreeMap<String, Style>,
    pub sheets: Vec<DesignedSheet>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Style {
    pub bold: bool,
    pub italic: bool,
    pub wrap: bool,
    pub size: Option<f64>,
    pub font: Option<String>,
    pub color: Option<String>,
    pub fill: Option<String>,
    /// thin | medium | thick, on all four sides.
    pub border: Option<String>,
    pub border_color: Option<String>,
    /// left | center | right
    pub align: Option<String>,
    /// top | middle | bottom
    pub valign: Option<String>,
    /// An Excel number format: `#,##0.00`, `0%`, `yyyy-mm-dd`.
    pub num: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DesignedSheet {
    pub name: String,
    /// `{"A": 26, "B:D": 14}`, in characters. Columns not named fit their content.
    pub columns: BTreeMap<String, f64>,
    /// `{"1": 30}`, in points.
    pub heights: BTreeMap<String, f64>,
    /// The first cell that scrolls.
    pub freeze: Option<String>,
    pub tab: Option<String>,
    pub landscape: bool,
    pub cells: Vec<Cells>,
    pub rules: Vec<Rule>,
    pub dropdowns: Vec<Dropdown>,
    /// Ranges, header row included.
    pub tables: Vec<String>,
    pub charts: Vec<ChartSpec>,
}

/// `value` at one cell, or a `rows` block that starts there; `cols` styles a block per
/// column, over `style`.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Cells {
    pub at: String,
    pub value: Value,
    pub rows: Vec<Vec<Value>>,
    pub style: Option<String>,
    pub cols: Vec<Option<String>>,
    pub merge: Option<String>,
}

/// One of: a `formula` that turns a `style` on, a data `bar` colour, a 3-colour `scale`.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Rule {
    pub range: String,
    pub formula: Option<String>,
    pub style: Option<String>,
    pub bar: Option<String>,
    pub scale: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dropdown {
    pub range: String,
    pub list: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChartSpec {
    /// column | bar | line | area | pie | doughnut
    pub kind: String,
    pub at: String,
    #[serde(default)]
    pub title: Option<String>,
    pub series: Vec<Series>,
    /// Width and height in px.
    #[serde(default)]
    pub size: Option<(u32, u32)>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Series {
    #[serde(default)]
    pub name: String,
    /// Ranges on this sheet, or `Sheet!A1:A9` on another.
    pub categories: String,
    pub values: String,
    #[serde(default)]
    pub color: Option<String>,
}

pub(super) type Res<T = ()> = Result<T, String>;
/// Both corners: first row, first column, last row, last column.
pub(super) type Area = (u32, u16, u32, u16);

/// `B4` → (3, 1).
pub(super) fn cell(at: &str) -> Res<(u32, u16)> {
    let bad = || format!("'{at}' is not a cell like B4");
    let split = at.find(|c: char| c.is_ascii_digit()).ok_or_else(bad)?;
    let (column, row) = at.split_at(split);
    let row: u32 = row.parse().map_err(|_| bad())?;
    if !(1..=1_048_576).contains(&row) {
        return Err(bad());
    }
    Ok((row - 1, self::column(column).ok_or_else(bad)?))
}

/// `AB` → 27. None past Excel's last column, XFD.
pub(super) fn column(name: &str) -> Option<u16> {
    let name = name.to_ascii_uppercase();
    let fine = (1..=3).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_uppercase());
    fine.then(|| column_name_to_number(&name))
        .filter(|c| *c < 16_384)
}

/// `B4:E12`, or one cell as both corners.
pub(super) fn area(range: &str) -> Res<Area> {
    let (from, to) = range.split_once(':').unwrap_or((range, range));
    let ((r1, c1), (r2, c2)) = (cell(from)?, cell(to)?);
    if r2 < r1 || c2 < c1 {
        return Err(format!("the range '{range}' runs backwards"));
    }
    Ok((r1, c1, r2, c2))
}

pub(super) fn color(hex: &str) -> Res<Color> {
    let digits = hex.trim_start_matches('#');
    match u32::from_str_radix(digits, 16) {
        Ok(rgb) if digits.len() == 6 => Ok(Color::RGB(rgb)),
        _ => Err(format!("'{hex}' is not a colour like #0E6E5C")),
    }
}

/// A formula that only works on this workbook. The text may come from a web page, and a
/// few formulas reach outside the file the moment it opens: they fetch an address, read
/// another workbook, or start a program (DDE's `=cmd|…`).
pub(super) fn formula(text: &str) -> Res<&str> {
    static WORDS: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#""(?:[^"]|"")*""#).expect("valid"));
    static OUTSIDE: LazyLock<Regex> = LazyLock::new(|| {
        let reach = r"(?i)\b(webservice|image|rtd|dde|call|exec|register(\.id)?|sql\.request|py|import\w+)\s*\(";
        // `|` is DDE. What stands before a `!` is a sheet, unless it has a mark no sheet
        // name may have: then it is another file. `[b.xlsx]S!`, `b.xlsx!`, `'C:\x\[b]S'!`.
        let file = r"\][^\[\]\s(),;+*/&=<>'-]*!|\.xl\w*!|'(?:[^']|'')*[\[\]\\/?*](?:[^']|'')*'!";
        Regex::new(&format!(r"{reach}|\||{file}")).expect("valid")
    });
    if OUTSIDE.is_match(&WORDS.replace_all(text, "\"\"")) {
        return Err(format!(
            "the formula {text} reaches outside this workbook, which is not allowed; put the \
             value itself in the cell"
        ));
    }
    Ok(text)
}

#[cfg(test)]
#[path = "tests/workbook.rs"]
mod tests;
