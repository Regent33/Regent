//! A designed `Workbook` → the bytes of a real .xlsx, one step at a time per sheet.
//! Every problem comes back as a sentence that names the sheet and the cell.

use super::workbook::{ChartSpec, DesignedSheet, Res, Rule, Workbook, area, cell, color};
use super::workbook::{column, formula};
use super::workbook_cells::{Styles, look, styles, text, write};
use rust_xlsxwriter::{
    Chart, ChartFormat, ChartLine, ChartSolidFill, ChartType, ConditionalFormat3ColorScale,
    ConditionalFormatDataBar, ConditionalFormatFormula, DataValidation, Table, TableColumn,
    TableStyle, Worksheet,
};
use serde_json::Value;
use std::collections::HashMap;

pub(super) fn build(book: &Workbook) -> Res<Vec<u8>> {
    let styles = styles(book)?;
    let mut out = rust_xlsxwriter::Workbook::new();
    for s in &book.sheets {
        sheet(out.add_worksheet(), s, &styles, book)
            .map_err(|e| format!("sheet '{}': {e}", s.name))?;
    }
    out.save_to_buffer().map_err(text)
}

/// Columns the model did not size fit their content, up to this many px.
const WIDEST: u32 = 420;

fn sheet(ws: &mut Worksheet, s: &DesignedSheet, styles: &Styles, book: &Workbook) -> Res {
    ws.set_name(&s.name).map_err(text)?;
    ws.set_autofit_max_width(WIDEST);
    let mut headers = HashMap::new();
    // Merged cells last: a long merged title must not widen the one column it starts in.
    let (merged, plain): (Vec<_>, Vec<_>) = s.cells.iter().partition(|c| c.merge.is_some());
    for (i, block) in plain.iter().chain(&merged).enumerate() {
        if i == plain.len() {
            ws.autofit();
        }
        let (r0, c0) = cell(&block.at)?;
        // The merge first, empty; then the value lands in its corner like in any cell,
        // so a merged cell can hold a number or a formula, not only text.
        if let Some(range) = &block.merge {
            let (r1, c1, r2, c2) = area(range)?;
            ws.merge_range(r1, c1, r2, c2, "", &look(styles, block.style.as_ref())?.0)
                .map_err(|e| format!("merge {range}: {e}"))?;
        }
        let one = [vec![block.value.clone()]];
        let rows = if block.rows.is_empty() {
            &one[..]
        } else {
            &block.rows[..]
        };
        for (r, row) in (r0..).zip(rows) {
            for (j, value) in row.iter().enumerate() {
                let c = u16::try_from(usize::from(c0) + j).map_err(text)?;
                let name = block.cols.get(j).and_then(Option::as_ref);
                let look = look(styles, name.or(block.style.as_ref()))?;
                if let Value::String(_) | Value::Number(_) = value {
                    let words = value
                        .as_str()
                        .map_or_else(|| value.to_string(), str::to_owned);
                    headers.insert((r, c), (words, look.0.clone()));
                }
                write(ws, (r, c), value, &look)
                    .map_err(|e| format!("block at {}, row {}: {e}", block.at, r + 1))?;
            }
        }
    }
    if merged.is_empty() {
        ws.autofit();
    }
    frame(ws, s)?;
    for rule in &s.rules {
        conditional(ws, rule, styles).map_err(|e| format!("rule on {}: {e}", rule.range))?;
    }
    for d in &s.dropdowns {
        let (r1, c1, r2, c2) = area(&d.range)?;
        let choices = DataValidation::new().allow_list_strings(&d.list);
        choices
            .and_then(|v| ws.add_data_validation(r1, c1, r2, c2, &v).map(|_| ()))
            .map_err(|e| format!("dropdown on {}: {e}", d.range))?;
    }
    for range in &s.tables {
        // Keep the header the model wrote, text AND look: a bare table renames it
        // "Column1…" and repaints it in Excel's own blue.
        let (r1, c1, r2, c2) = area(range)?;
        let header = |c| {
            let (words, look) = headers.get(&(r1, c)).cloned().unwrap_or_default();
            TableColumn::new().set_header(words).set_header_format(look)
        };
        let columns: Vec<_> = (c1..=c2).map(header).collect();
        // Grey stripes go with any design; the default ones are blue.
        let table = Table::new()
            .set_columns(&columns)
            .set_style(TableStyle::Light1);
        ws.add_table(r1, c1, r2, c2, &table)
            .map_err(|e| format!("table {range}: {e}"))?;
    }
    for spec in &s.charts {
        let (r, c) = cell(&spec.at)?;
        let made = chart(book, &s.name, spec).map_err(|e| format!("chart at {}: {e}", spec.at))?;
        ws.insert_chart(r, c, &made).map_err(text)?;
    }
    Ok(())
}

/// Sizes, frozen panes, and a coloured tab or else a print that is one page wide.
fn frame(ws: &mut Worksheet, s: &DesignedSheet) -> Res {
    for (names, width) in &s.columns {
        let (from, to) = names.split_once(':').unwrap_or((names, names));
        let bad = || format!("'{names}' in `columns` is not a column like A or B:D");
        let (a, b) = (column(from).ok_or_else(bad)?, column(to).ok_or_else(bad)?);
        ws.set_column_range_width(a, b, *width).map_err(text)?;
    }
    for (row, height) in &s.heights {
        let (r, _) = cell(&format!("A{row}"))?;
        ws.set_row_height(r, *height).map_err(text)?;
    }
    if let Some(at) = &s.freeze {
        let (r, c) = cell(at)?;
        ws.set_freeze_panes(r, c).map_err(text)?;
    }
    if s.landscape {
        ws.set_landscape();
    }
    // ponytail: never both. rust_xlsxwriter 0.96 writes the two in an order Excel refuses
    // to open; set both once the library puts `tabColor` before `pageSetUpPr`.
    match &s.tab {
        Some(tab) => ws.set_tab_color(color(tab)?),
        None => ws.set_print_fit_to_pages(1, 0),
    };
    Ok(())
}

fn conditional(ws: &mut Worksheet, rule: &Rule, styles: &Styles) -> Res {
    let (r1, c1, r2, c2) = area(&rule.range)?;
    let added = if let Some(bar) = &rule.bar {
        let bar = ConditionalFormatDataBar::new().set_fill_color(color(bar)?);
        ws.add_conditional_format(r1, c1, r2, c2, &bar.set_solid_fill(true))
    } else if let [low, middle, high] = rule.scale.as_slice() {
        let scale = ConditionalFormat3ColorScale::new()
            .set_minimum_color(color(low)?)
            .set_midpoint_color(color(middle)?)
            .set_maximum_color(color(high)?);
        ws.add_conditional_format(r1, c1, r2, c2, &scale)
    } else if let Some(test) = &rule.formula {
        let test = ConditionalFormatFormula::new().set_rule(formula(test)?);
        let shown = test.set_format(look(styles, rule.style.as_ref())?.0);
        ws.add_conditional_format(r1, c1, r2, c2, &shown)
    } else {
        return Err("needs a `formula` with a `style`, a `bar` colour, or a `scale` of 3".into());
    };
    added.map(|_| ()).map_err(text)
}

/// A chart's words. The library takes `=…` and `Sheet!A1` for a reference to a cell.
fn label(words: &str) -> Res<&str> {
    match words.starts_with('=') || words.contains('!') {
        true => formula(words),
        false => Ok(words),
    }
}

fn chart(book: &Workbook, sheet: &str, spec: &ChartSpec) -> Res<Chart> {
    let kind = match spec.kind.as_str() {
        "column" => ChartType::Column,
        "bar" => ChartType::Bar,
        "line" => ChartType::Line,
        "area" => ChartType::Area,
        "pie" => ChartType::Pie,
        "doughnut" => ChartType::Doughnut,
        other => {
            return Err(format!(
                "no kind '{other}'; there are: column, bar, line, area, pie, doughnut"
            ));
        }
    };
    // A range on this sheet, or `Other sheet!B2:B9`.
    let range = |text: &str| -> Res<(String, u32, u16, u32, u16)> {
        let (name, cells) = text.rsplit_once('!').unwrap_or((sheet, text));
        let name = name.trim_matches('\'');
        if !book.sheets.iter().any(|s| s.name == name) {
            return Err(format!("no sheet '{name}' in this workbook"));
        }
        let (r1, c1, r2, c2) = area(&cells.replace('$', ""))?;
        Ok((name.to_owned(), r1, c1, r2, c2))
    };
    let mut chart = Chart::new(kind);
    for s in &spec.series {
        let (c, v) = (range(&s.categories)?, range(&s.values)?);
        let series = chart.add_series();
        series
            .set_categories((c.0.as_str(), c.1, c.2, c.3, c.4))
            .set_values((v.0.as_str(), v.1, v.2, v.3, v.4));
        if !s.name.is_empty() {
            series.set_name(label(&s.name)?);
        }
        if let Some(ink) = &s.color {
            let (ink, mut format) = (color(ink)?, ChartFormat::new());
            if spec.kind == "line" {
                format.set_line(ChartLine::new().set_color(ink));
            } else {
                format.set_solid_fill(ChartSolidFill::new().set_color(ink));
            }
            series.set_format(&mut format);
        }
    }
    if let Some(title) = &spec.title {
        chart.title().set_name(label(title)?);
    }
    if spec.series.len() < 2 && !matches!(spec.kind.as_str(), "pie" | "doughnut") {
        chart.legend().set_hidden();
    }
    if let Some((w, h)) = spec.size {
        chart.set_width(w).set_height(h);
    }
    Ok(chart)
}
