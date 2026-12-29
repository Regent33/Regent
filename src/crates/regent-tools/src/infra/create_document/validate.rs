//! Per-format validation for a `DocumentSpec`: confirm the array that drives the
//! requested `format` is present, and — for PPTX — that every `layout` hint is
//! one the deck renderer understands. A hallucinated diagram-only value like
//! `layout: "compare"` (paired with `items`/`points`, which
//! `#[serde(deny_unknown_fields)]` already rejects) thus fails with a sentence
//! instead of silently degrading to title-only slides. Kept apart from `model`
//! so the struct definitions stay under the file-size rule.

use super::authored;
use super::model::{CHART_KINDS, DocFormat, DocumentSpec, PPTX_LAYOUTS, Slide, Table};

/// What fits on one 16:9 slide at a readable size.
///
/// Unenforced, a model hands over 35 bullets and 1,000 characters for a single
/// slide — measured, not guessed, on a deck the owner reported as unusable —
/// and every renderer then does the only thing it can with a fixed-height text
/// box: overflow it. The lines overlap and the slide is a wall of text. No
/// layout engine can rescue content that was the wrong shape before rendering
/// started, so it is refused here, where the model can still fix it.
const MAX_BULLETS: usize = 10;
/// `grid` draws each bullet as a card in two columns, so its ceiling is lower
/// than a bullet list's and is geometric rather than a matter of taste: cards
/// are at least 0.9in tall with 0.4in gaps below a 2.2in heading, so six (three
/// rows) is the most that fits on a 7.5in slide. A 13-item grid ran off the
/// bottom of the slide entirely.
const MAX_GRID_ITEMS: usize = 6;
const MAX_BODY_CHARS: usize = 700;
/// One bullet is a line, not a paragraph. The same deck had a 406-character
/// "bullet" — prose that belongs in `notes`, or in its own slide.
const MAX_BULLET_CHARS: usize = 200;

/// What fits in a table before it stops being readable. A slide is tighter than
/// a page: eight rows is already the whole body area.
const MAX_TABLE_COLUMNS: usize = 8;
const MAX_SLIDE_TABLE_ROWS: usize = 8;

/// Below this, a document is short enough that plain prose is a fair choice.
/// At or above it, text-only output is the "every document looks the same"
/// failure — and it is what a model produces by default, because every visual
/// field is optional and omitting them is always the least work. A 24-slide
/// deck and an 18-section report arrived with no image, table, chart or placed
/// element between them.
const VISUALS_REQUIRED_FROM: usize = 5;

/// Whether anything on this slide is not a line of text.
fn slide_has_visual(slide: &Slide) -> bool {
    slide.image.is_some()
        || slide.table.is_some()
        || slide.chart.is_some()
        || !slide.elements.is_empty()
}

/// Table shape problems, phrased as instructions. `None` when it is fine.
fn table_problem(table: &Table, slide_bound: bool) -> Option<String> {
    if table.rows.is_empty() {
        return Some("has a table with no `rows`".to_owned());
    }
    let columns = table.columns();
    if columns > MAX_TABLE_COLUMNS {
        return Some(format!(
            "has a {columns}-column table (max {MAX_TABLE_COLUMNS}) — drop columns, or turn the \
             table on its side so the long axis is rows"
        ));
    }
    if slide_bound && table.rows.len() > MAX_SLIDE_TABLE_ROWS {
        return Some(format!(
            "has a {}-row table on one slide (max {MAX_SLIDE_TABLE_ROWS}) — split it across \
             slides, or put the full table in a document instead",
            table.rows.len()
        ));
    }
    None
}

/// The density problem with one slide, phrased as an instruction. `None` when
/// the slide is fine.
fn density_problem(slide: &Slide) -> Option<String> {
    if let Some(chart) = &slide.chart {
        if !CHART_KINDS.contains(&chart.kind.as_str()) {
            return Some(format!(
                "has an unknown chart kind '{}' — valid kinds are: {}",
                chart.kind,
                CHART_KINDS.join(", ")
            ));
        }
        // A series whose labels and values disagree draws a chart that silently
        // omits points, which is worse than refusing to draw one.
        if let Some(bad) = chart
            .series
            .iter()
            .find(|s| s.labels.len() != s.values.len())
        {
            return Some(format!(
                "has a chart series '{}' with {} labels but {} values — they must match",
                bad.name,
                bad.labels.len(),
                bad.values.len()
            ));
        }
        if chart.series.iter().all(|s| s.values.is_empty()) {
            return Some("has a chart with no data".to_owned());
        }
    }
    if let Some(table) = &slide.table
        && let Some(problem) = table_problem(table, true)
    {
        return Some(problem);
    }
    let body: usize = slide.bullets.iter().map(|b| b.chars().count()).sum();
    let count = slide.bullets.len();
    let is_grid = slide
        .layout
        .as_deref()
        .is_some_and(|l| l.trim().eq_ignore_ascii_case("grid"));
    if is_grid && count > MAX_GRID_ITEMS {
        return Some(format!(
            "is a `grid` of {count} cards (max {MAX_GRID_ITEMS}) — they would run off the bottom \
             of the slide. Split it, or drop `layout: \"grid\"` to use a plain bullet list"
        ));
    }
    if count > MAX_BULLETS {
        return Some(format!(
            "has {count} bullets (max {MAX_BULLETS}) — split it across {} slides",
            count.div_ceil(MAX_BULLETS)
        ));
    }
    if body > MAX_BODY_CHARS {
        return Some(format!(
            "carries {body} characters of bullets (max {MAX_BODY_CHARS}) — split it, or move the \
             detail into `notes`"
        ));
    }
    if let Some(long) = slide
        .bullets
        .iter()
        .find(|b| b.chars().count() > MAX_BULLET_CHARS)
    {
        return Some(format!(
            "has a {}-character bullet (max {MAX_BULLET_CHARS}) starting \"{}…\" — a bullet is a \
             line, not a paragraph; shorten it or move it into `notes`",
            long.chars().count(),
            long.chars().take(40).collect::<String>(),
        ));
    }
    None
}

impl DocumentSpec {
    /// Confirms the spec that drives this format is actually present and, for a
    /// deck, that every layout hint is one the renderer understands. Returns a
    /// descriptive message (surfaced to the model as a tool error) otherwise.
    pub fn validate(&self) -> Result<(), String> {
        if authored::is_authored(self) {
            return authored::check(self);
        }
        match self.format {
            DocFormat::Pdf | DocFormat::Docx => {
                if self.sections.is_empty() && self.title.is_none() {
                    return Err(format!(
                        "format '{}' needs `sections` (or at least a `title`); none were provided",
                        self.format.as_str()
                    ));
                }
                for section in &self.sections {
                    if let Some(table) = &section.table
                        && let Some(problem) = table_problem(table, false)
                    {
                        return Err(format!(
                            "section '{}' {problem}",
                            section.heading.as_deref().unwrap_or("(untitled)")
                        ));
                    }
                }
                let has_visual = self
                    .sections
                    .iter()
                    .any(|s| s.image.is_some() || s.table.is_some());
                if !has_visual && self.sections.len() >= VISUALS_REQUIRED_FROM {
                    return Err(format!(
                        "this is {} sections of unbroken prose with no figure or table anywhere. \
                         Add at least one: `table` for anything tabular, or `image` with a \
                         `query` like {{\"query\": \"tim burton portrait\"}} — a real photo is \
                         fetched for you, no key needed. Then retry.",
                        self.sections.len()
                    ));
                }
            }
            DocFormat::Pptx => {
                if self.slides.is_empty() {
                    return Err(
                        "format 'pptx' needs a non-empty `slides` array (each with a `title`)"
                            .to_owned(),
                    );
                }
                for slide in &self.slides {
                    if let Some(layout) = &slide.layout {
                        let hint = layout.trim().to_ascii_lowercase();
                        if !PPTX_LAYOUTS.contains(&hint.as_str()) {
                            return Err(format!(
                                "slide '{}' has unknown layout '{layout}'; valid PPTX layouts are: \
                                 {}. Use `grid` plus bullets for a comparison inside a deck.",
                                slide.title,
                                PPTX_LAYOUTS.join(", "),
                            ));
                        }
                    }
                }
                // Every offender at once, not the first: reporting one at a
                // time costs the model a whole round trip per slide, and a
                // deck that is too dense is usually too dense throughout.
                let crowded: Vec<String> = self
                    .slides
                    .iter()
                    .filter_map(|slide| {
                        density_problem(slide).map(|why| format!("'{}' {why}", slide.title))
                    })
                    .collect();
                // Both problems in ONE message. Reporting them one at a time
                // cost a guaranteed second rejection: a deck with no visuals is
                // usually also too dense, so the model fixed the visuals, sent
                // it back, and was refused again for the crowding it was never
                // told about.
                let mut problems: Vec<String> = Vec::new();
                if self.slides.len() >= VISUALS_REQUIRED_FROM
                    && !self.slides.iter().any(slide_has_visual)
                {
                    problems.push(format!(
                        "nothing visual on any of the {} slides — add at least one `image` (a \
                         `query` like {{\"query\": \"tim burton portrait\"}} fetches a real photo, \
                         no key needed), `table`, `chart`, or `elements` block",
                        self.slides.len()
                    ));
                }
                if !crowded.is_empty() {
                    problems.push(format!(
                        "{} slide(s) hold more than fits and would render as overlapping text: {}",
                        crowded.len(),
                        crowded.join("; "),
                    ));
                }
                if !problems.is_empty() {
                    return Err(format!(
                        "this deck needs {} fix(es) before it can be written — make ALL of them \
                         now, in this turn, then retry. {}",
                        problems.len(),
                        problems.join(". Also: "),
                    ));
                }
            }
            DocFormat::Xlsx => {
                if let Some(book) = &self.workbook {
                    return if book.sheets.is_empty() {
                        Err("`workbook` needs at least one sheet in `sheets`".to_owned())
                    } else {
                        Ok(())
                    };
                }
                if self.sheets.is_empty() {
                    return Err(
                        "format 'xlsx' needs a non-empty `sheets` array (each with `name` + `rows`)"
                            .to_owned(),
                    );
                }
                if let Some(empty) = self.sheets.iter().find(|s| s.rows.is_empty()) {
                    return Err(format!("sheet '{}' has no `rows`", empty.name));
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "tests/validate.rs"]
mod tests;
