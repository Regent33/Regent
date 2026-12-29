//! The `create_document` tool definition — the JSON schema and description the
//! model sees. Kept apart from the executor so the (large) schema doesn't crowd
//! the run logic.

use regent_kernel::ToolDefinition;
use serde_json::json;

/// The `slides` array schema — its own function because inlining it hit
/// `json!`'s recursion limit once slides gained charts and tables. Splitting
/// on the array boundary keeps each macro shallow and each block readable.
fn slides_schema() -> serde_json::Value {
    json!({
        "type": "array",
        "description": "Slides — drive pptx. DESIGN the deck, do not dump the research \
                        into it. Hard limits, enforced: at most 10 bullets and 700 \
                        characters of bullets per slide, and no bullet over 200 \
                        characters — a slide that exceeds them is REFUSED, because it \
                        renders as overlapping text. Split dense material across more \
                        slides (a 25-line topic is three slides, not one), put prose in \
                        `notes`, vary `layout` slide to slide, and reach for `image` \
                        and `elements` — a deck of identical bullet lists is the one \
                        outcome to avoid.",
        "items": {"type": "object", "properties": {
            "title": {"type": "string"},
            "subtitle": {"type": "string"},
            "bullets": {"type": "array", "items": {"type": "string"}},
            "notes": {"type": "string"},
            "layout": {
                "type": "string",
                "enum": ["cover", "content", "section", "split", "chart", "grid", "blank"],
                "description": "Optional per-slide layout; omitted → chosen from the slide's content. \
                                `grid` renders the slide's bullets as numbered cards (agenda/overview look)."
            },
            "chart": {
                "type": "object",
                "description": "A native, editable PowerPoint chart. Whenever the point \
                                is a trend, a share, or a comparison of numbers, this \
                                beats listing the numbers as bullets. Pairs with \
                                `layout: \"chart\"` (full width) or `split`/`content` \
                                (beside the text).",
                "properties": {
                    "kind": {"type": "string", "enum": ["bar", "line", "pie"]},
                    "series": {
                        "type": "array",
                        "description": "One entry per series; `labels` and `values` must be the same length.",
                        "items": {"type": "object", "properties": {
                            "name": {"type": "string"},
                            "labels": {"type": "array", "items": {"type": "string"}},
                            "values": {"type": "array", "items": {"type": "number"}}
                        }, "required": ["labels", "values"]}
                    }
                },
                "required": ["kind", "series"]
            },
            "table": {
                "type": "object",
                "description": "A real PowerPoint table on this slide. Max 8 columns \
                                and 8 rows — a slide is not a spreadsheet; a longer \
                                table belongs in a document. Bullets may sit above it \
                                as a lead-in.",
                "properties": {
                    "headers": {"type": "array", "items": {"type": "string"}},
                    "rows": {"type": "array", "items": {"type": "array", "items": {"type": "string"}}},
                    "caption": {"type": "string"}
                },
                "required": ["rows"]
            },
            "elements": {
                "type": "array",
                "description": "Shapes and text you place on a template slide; to compose a whole \
                                deck, use `html` instead. Each is {kind: 'text'|'shape'|'image', \
                                x, y, w, h, ...} in INCHES on a 13.33x7.5 slide, over a named \
                                layout or alone on 'blank'. \
                                text: text/fontSize/fontFace/color/bold/italic/align/valign. \
                                shape: `shape` names one of rect, roundRect, circle, \
                                ellipse, triangle, diamond, pentagon, hexagon, octagon, star, \
                                heart, cloud, plus, donut, pie, arc, parallelogram, trapezoid, \
                                line, arrow, leftArrow, upArrow, downArrow, chevron, callout, \
                                bubble; plus fill/line/lineWidth/dashed/transparency (0-100, for \
                                a tinted panel behind text). Any element takes `rotate` in \
                                degrees. image: imageBase64. Omitted colours and fonts fall back \
                                to the deck theme, so shapes stay on-palette. Max 60 per slide.",
                "items": {"type": "object"}
            },
            "image": {
                "type": "object",
                "description": "Optional visual for this slide, sourced by ONE of (checked in order): \
                                `query` — a few search words; a matching, commercially-licensed photo \
                                is fetched keylessly and embedded (the easiest way to illustrate a \
                                slide, no image key needed); `url` — a direct image link; or `path` — \
                                a local PNG/JPEG you already have. Add `alt_text` for accessibility. A \
                                source that can't be resolved is skipped and reported in `image_notes`, \
                                never fatal.",
                "properties": {
                    "query": {"type": "string", "description": "Search words, e.g. 'stanford campus autumn'. A relevant photo is downloaded and embedded automatically."},
                    "url": {"type": "string", "description": "Direct link to an image to download and embed."},
                    "path": {"type": "string", "description": "Local PNG/JPEG path (e.g. one you generated with image_generation or extracted via read_document)."},
                    "alt_text": {"type": "string"}
                }
            }
        }, "required": ["title"]}
    })
}

#[must_use]
pub fn definition() -> ToolDefinition {
    ToolDefinition {
        name: "create_document".into(),
        description: "Create or edit a PDF/Word/PowerPoint/Excel file. \
                      \
                      YOU are the designer — the fields below are a medium, not a form to fill in. \
                      Reach for the right one: `table` for anything tabular (PDF, Word AND slides — \
                      never flatten rows into bullets), `chart` for a trend or a comparison of \
                      numbers, `image` (a `query` fetches a real photo, no key needed), and a \
                      `layout` chosen per slide. When the SHAPE of the thing matters, take the \
                      whole canvas: write the page or deck yourself in `html` + `css`, or the \
                      spreadsheet in `workbook`. \
                      \
                      Density is enforced, not advised: a slide over 10 bullets / 700 characters, a \
                      `grid` over 6 cards, or a bullet over 200 characters is REFUSED, because it \
                      renders as overlapping text. Split it rather than cramming it. \
                      \
                      A relative path saves under the artifacts directory, and everything you \
                      create in one conversation is grouped in one folder automatically. Pass an \
                      absolute path only when the user names a location. To revise a file this tool \
                      made, pass `operation: \"edit\"` with the same `path` and a `patch` of just \
                      the fields to change."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "format": {"type": "string", "enum": ["pdf", "docx", "pptx", "xlsx"]},
                "path": {"type": "string", "description": "Output file path. For an edit, the path returned when the file was created."},
                "operation": {
                    "type": "string",
                    "enum": ["create", "edit"],
                    "description": "Defaults to 'create'. 'edit' reloads the saved spec of a file this tool made and applies `patch`."
                },
                "patch": {
                    "type": "object",
                    "description": "Edit only: a JSON merge-patch over the saved spec. Set a field to change it, or to null to remove it; arrays replace wholesale (resupply the full slides/sections/sheets array to change one)."
                },
                "preview": {
                    "type": "boolean",
                    "description": "When true, also render a background <file>.preview.png so you can `vision_analyze` it and fix layout/contrast/overflow, then edit. On by default for `html`. A deck made from `slides` needs LibreOffice (else a note is returned)."
                },
                "title": {"type": "string"},
                "theme": {
                    "description": "Optional look, applied to all four formats. Either a preset name \
                                    (midnight | warm-editorial | mono | forest | royal) or a custom \
                                    palette object with any of: background, text, accent, muted, \
                                    coverBackground, coverText, titleFont, bodyFont (6-hex colors, \
                                    no '#'), plus optional `base` preset to inherit from. Omitted → \
                                    a palette is generated from the content (unique per document, \
                                    contrast-checked), so leaving it off is safe; set it when the \
                                    subject calls for a specific mood."
                },
                "sections": {
                    "type": "array",
                    "description": "Prose blocks — drive pdf/docx.",
                    "items": {"type": "object", "properties": {
                        "heading": {"type": "string"},
                        "paragraphs": {"type": "array", "items": {"type": "string"}},
                        "bullets": {"type": "array", "items": {"type": "string"}},
                        "table": {
                            "type": "object",
                            "description": "A real table — a Word table in DOCX, a laid-out table \
                                            in PDF. Use it for ANYTHING tabular (comparisons, \
                                            figures, specs, schedules); flattening rows into \
                                            bullets is what makes a document unreadable. Max 8 \
                                            columns.",
                            "properties": {
                                "headers": {"type": "array", "items": {"type": "string"}, "description": "Column headers; omit for a table with no header row."},
                                "rows": {"type": "array", "items": {"type": "array", "items": {"type": "string"}}, "description": "Row cells as strings — format numbers the way you want them shown."},
                                "caption": {"type": "string"}
                            },
                            "required": ["rows"]
                        },
                        "image": {
                            "type": "object",
                            "description": "Optional figure for this section (PDF only), sourced by ONE of \
                                            `query` (keyless photo lookup), `url`, or `path` — same as slide \
                                            images. Add `alt_text`. Unresolvable sources land in `image_notes`.",
                            "properties": {
                                "query": {"type": "string"},
                                "url": {"type": "string"},
                                "path": {"type": "string"},
                                "alt_text": {"type": "string"}
                            }
                        }
                    }}
                },
                "html": {
                    "type": "string",
                    "description": "pdf, pptx, docx: the document as you would write a web page, \
                                    used INSTEAD of `sections`/`slides`. Best when its look is \
                                    part of the point (pitch deck, invoice, resume, one-pager); \
                                    `sections` suits a plain report. A deck is one \
                                    `<section class=\"slide\">` per slide, 1280x720 px. PowerPoint \
                                    and Word get native, editable text, shapes and tables. A \
                                    chart is `<div data-chart='{\"kind\":\"bar\",\"series\":[…]}'>`. \
                                    Scripts and web links to files do not load."
                },
                "css": {"type": "string", "description": "The design for `html`. Set --bg --ink --muted --accent --display --body on :root. Read the `documents` skill's design guide first."},
                "images": {"type": "object", "description": "Pictures for `html`: name → {query|url|path}, shown with `<img src=\"name\">`."},
                "workbook": {
                    "type": "object",
                    "description": "xlsx: a designed workbook used INSTEAD of `sheets`, for formulas \
                                    and looks: {styles: {name: {bold, color, fill, num, border, \
                                    align…}}, sheets: [{name, columns, freeze, cells: [{at: \"A4\", \
                                    value | rows, style | cols, merge}], rules, dropdowns, tables, \
                                    charts}]}. A string starting with = is a formula. The \
                                    `documents` skill shows a full one."
                },
                "slides": slides_schema(),
                "sheets": {
                    "type": "array",
                    "description": "Worksheets — drive xlsx.",
                    "items": {"type": "object", "properties": {
                        "name": {"type": "string"},
                        "rows": {"type": "array", "items": {"type": "array"}},
                        "header": {"type": "boolean"}
                    }, "required": ["name", "rows"]}
                }
            },
            "required": ["format", "path"]
        }),
        toolset: "documents".into(),
    }
}

#[cfg(test)]
mod tests {
    /// Advice on designing belongs in the `documents` skill; this is sent whole every
    /// time the tool is loaded. 2,400 is about what it weighed before it learned to take
    /// HTML and workbooks (chars/4, as in the deacon's `token_budget.rs`).
    #[test]
    fn the_schema_stays_as_light_as_it_was() {
        let tool = super::definition();
        let size = (tool.description.len() + tool.parameters.to_string().len()) / 4;
        assert!(size <= 2_400, "create_document weighs {size} tokens");
    }
}
