# Design a workbook

Send `workbook` to `create_document` with `format` `xlsx`. It is the spreadsheet as data:
styles with names, cells anywhere, and the parts Excel is good at. Use it for anything with
totals, statuses or a chart. For a plain hand-over of rows, `sheets` is enough.

```json
{
  "styles": {
    "title": { "bold": true, "size": 18, "font": "Cambria", "color": "#16222E" },
    "head": { "bold": true, "color": "#FFFFFF", "fill": "#0E6E5C", "align": "center", "border": "thin", "border_color": "#0E6E5C" },
    "text": { "border": "thin", "border_color": "#D5DBE1" },
    "money": { "num": "₱#,##0", "border": "thin", "border_color": "#D5DBE1" },
    "date": { "num": "d mmm yyyy", "border": "thin", "border_color": "#D5DBE1" },
    "total": { "bold": true, "num": "₱#,##0", "fill": "#EEF6F4" },
    "over": { "bold": true, "color": "#9C1C1C", "fill": "#FDECEC" }
  },
  "sheets": [{
    "name": "Q3 budget",
    "tab": "#0E6E5C",
    "columns": { "A": 26, "B:D": 14 },
    "heights": { "1": 30 },
    "freeze": "A4",
    "landscape": true,
    "cells": [
      { "at": "A1", "value": "Store operations: Q3 2026", "style": "title", "merge": "A1:F1" },
      { "at": "A3", "rows": [["Category", "Planned", "Actual", "Difference", "Paid on", "Status"]], "style": "head" },
      { "at": "A4", "cols": ["text", "money", "money", "money", "date", "text"], "rows": [
        ["Marketing", 250000, 301000, "=B4-C4", "2026-07-14", "Over"],
        ["Cloud hosting", 96000, 91500, "=B5-C5", "2026-08-02", "On track"]
      ] },
      { "at": "A6", "rows": [["Total", "=SUM(B4:B5)", "=SUM(C4:C5)", "=B6-C6"]], "style": "total" }
    ],
    "rules": [
      { "range": "D4:D5", "formula": "=$D4<0", "style": "over" },
      { "range": "C4:C5", "bar": "#7FC4B6" }
    ],
    "dropdowns": [{ "range": "F4:F5", "list": ["On track", "Under", "Over"] }],
    "tables": ["A3:F5"],
    "charts": [{ "kind": "column", "at": "H3", "title": "Planned and actual", "size": [560, 320], "series": [
      { "name": "Planned", "categories": "A4:A5", "values": "B4:B5", "color": "#B8C9D4" },
      { "name": "Actual", "categories": "A4:A5", "values": "C4:C5", "color": "#0E6E5C" }
    ] }]
  }]
}
```

- A string that starts with `=` is a formula. Write totals and differences as formulas, never
  as numbers you worked out: the owner will change an input and expect the rest to follow.
- Give every number a format (`num`): `#,##0.00`, `0%`, `$#,##0`, `yyyy-mm-dd`. A date is
  written `2026-07-14` in a cell whose style shows dates.
- `cols` styles a block column by column; `style` covers the rest of it.
- `tables` ranges include their header row and leave the total row out. Tables bring filters and
  sorting. They can't overlap merged cells.
- A rule is one of: `formula` with `style`, a data `bar` colour, or a `scale` of three colours.
- Charts: `column`, `bar`, `line`, `area`, `pie`, `doughnut`. Another sheet's range is
  `Sheet name!A4:A9`.
- A sheet prints one page wide. One with a `tab` colour prints at full size instead.
- Formulas can't reach outside the workbook (no `WEBSERVICE`, `IMAGE`, or links to other files).
