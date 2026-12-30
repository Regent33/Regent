# Design a document in HTML and CSS

Send `html` (the content, body markup only) and `css` (the design) to `create_document`
with `format` `pdf`, `pptx` or `docx`. The page is laid out in a real browser. A PDF is
printed from it. PowerPoint and Word are rebuilt from it as native text, shapes, tables and
charts, so the file stays editable.

## Decide before you write

Make the page a **thing from the subject's own world**, not a "document about" it. Write the idea
as the first line of your CSS, as a comment, and hold every choice against it:

`/* The page is <a thing from their world>. The largest thing on it is <what the reader needs>. */`

- A price list for a bakery is its shelf: one row per bread, as tall as its price, warm brown fields.
- A report on solar roofs at six schools is a sunny day: a full yellow page, the result, 184,
  7 cm high, and one black bar per school with its name inside.
- An analyst's résumé is a ledger: each figure large on the left, what it means on the right, in
  the lettering of road signs because she plans truck routes.
- An invitation to a harbour festival is a tide table. A budget pitch is a till receipt.

Those are examples of the thinking. Don't reuse them. Take the first idea you have, ask "would
another company in this trade get the same page?", and if so take the next one.

**The idea has to be visible.** Naming a tower in the comment and then writing three columns is
the usual failure. Cover the words in your mind: can one still tell what the page is about, from
its shapes, its proportions and its colour alone? If not, build the thing out of boxes: floors,
shelves, lanes, a scale, a ticket's stub, rows of tiles.

Then check three numbers:

1. **Scale.** The largest thing is at least 8 times the body text on a page (90 pt or more is
   normal), 160 px or more on a slide. It is what the reader needs, not the name of the document.
2. **Fill.** The design reaches the bottom of the page. Give the page a height and share it out:
   `body { height: 261mm; display: grid; grid-template-rows: auto 1fr auto }` on A4 with 18 mm
   margins. Rows that grow beat an empty lower third.
3. **Few parts.** One bold move, one grid, two sizes besides the large one, one or two typefaces.
   At most three ruled lines on the whole page: space, size and colour separate things better.
   Say each fact once.

## Three ways to build a page

Start from one of these, or from a better one of your own. All fill an A4 page to its edges.

**One field.** A strong colour is the paper, and one figure or sentence takes half of it. An empty
half works only on such a field: on white it looks unfinished.

```css
@page { size: A4; margin: 0 }
body { height: 297mm; box-sizing: border-box; padding: 14mm; background: #7fc8f8;
       display: grid; grid-template-rows: auto 1fr auto }
.big { font: 700 150pt/.85 var(--display); letter-spacing: -.04em; align-self: end }
```

**The drawing is the layout.** The page has the subject's own scale, and the text sits on it where
it belongs: a tower with its floors down the left edge and each job beside the floors it covers, a
day from 6:00 to 22:00, a route with its stops. Size the parts from the numbers:

```css
.scale { display: grid; grid-template-rows: 14fr 9fr 6fr }  /* the real amounts, as heights */
.scale > div { border-top: 3px solid; padding: 3mm 14mm }
```

**The list is the poster.** Every row stretches, set as large as the longest one allows, from the
first line to the last. No header band, no footer band, no boxes.

```css
.rows { display: grid; grid-auto-rows: 1fr; font: 34pt/1 var(--display) }
.rows > div { display: flex; justify-content: space-between; align-items: center }
```

Text never touches the edge of a coloured box: give the box a padding of 5 mm or more.

## Signs of a template

People notice these at once. None of them, anywhere on the page:
- small capitals with wide letter-spacing, as a label, a heading or a footer
- a cream or off-white page with a serif title and an orange or brown accent; navy with teal;
  near-black with one neon colour
- one accent colour on every heading
- a line under every heading, row or section, or two lines where one would do
- words in capitals to make them look like labels
- a dark or coloured header band, then white, then a footer band
- three equal columns, or boxes with a number in each; grey rounded cards; pill-shaped badges
- a box with a coloured bar on its left
- a résumé with a tinted side panel
- every section built the same: heading, paragraph, three bullets
- headings that name a topic ("Summary", "Our services"). Say the finding: "Six roofs made 6%
  more than planned"
- slogans and sentences nobody asked for ("Quality you can trust", "Thank you for your support")

## Type and colour

Set these on `:root`, and use them: `--bg`, `--ink`, `--muted`, `--accent`, `--display`, `--body`.
Without them the page is black on white. Nothing else is styled for you, so every class is yours.

Pick a typeface for its character, one or two per document, and give a fallback:

| Typeface | Feels like | Comes with |
| --- | --- | --- |
| Bahnschrift | road signs, transport, engineering, data | Windows |
| Franklin Gothic Medium, Impact | newspapers, market stalls | Windows |
| Constantia, Sitka Text | long reading | Windows |
| Century Schoolbook | schools, public reports | Office |
| Rockwell | industry, posters, shop signs | Office |
| Gill Sans MT | museums, public service | Office |
| Bodoni MT, Bodoni MT Condensed | fashion, culture, invitations | Office |
| Garamond, Perpetua | books, law, ceremony | Office |
| Tw Cen MT, Tw Cen MT Condensed | architecture, 1930s geometry | Office |
| Cooper Black | food, toys, the 1970s | Office |
| Consolas, Cascadia Mono | code, receipts, tickets | Windows |

A PDF keeps its fonts. Word and PowerPoint need them on the reader's computer. Georgia, Calibri,
Cambria and Segoe UI are safe and say nothing: use them only for body text.

- Set large text tight: `line-height` 0.85 to 1, `letter-spacing` slightly negative.
- Colour comes from the thing itself: the paint, the paper, the uniform, the fruit. Use it as a
  whole field, edge to edge, or only on the few things that matter. Text needs a contrast of
  4.5 to 1.
- Draw simple data as part of the page: a bar can be a box whose width is the value, with its
  label inside. The length must match the number.
- Set widths on the outer box only. A heading with its own `width` runs off the page.

## A deck (`pptx`)

One `<section class="slide">` per slide, 1280 × 720 px, with `data-notes="…"` for speaker notes.

```html
<section class="slide cover" data-notes="Say who it is for.">
  <h1>Tindahan+ keeps the corner store stocked.</h1>
  <p>Seed round, 2026</p>
</section>
<section class="slide">
  <h2>Orders are up 4× since March.</h2>
  <div class="split">
    <div class="chart" data-chart='{"kind":"bar","series":[{"name":"Orders","labels":["Mar","Apr"],"values":[410,620]}]}'></div>
    <ul><li><b>212 stores</b> active</li><li><b>71%</b> order weekly</li></ul>
  </div>
</section>
```

- One claim per slide, as its title. Ordinary titles 44–64 px, body text 20 px or more.
- Everything must fit in 720 px of height: what runs past the edge is cut off in the preview
  and hangs off the slide in PowerPoint.
- Vary the composition with the point: one number filling the slide, a photo to three edges, a
  chart as wide as the slide with the claim inside it, a single sentence. The same title and
  bullets on every slide is the thing to avoid.
- `data-chart` takes `bar`, `line` or `pie`. Give the box a height; its CSS `color` colours it.

## A page (`pdf` and `docx`)

- Set the paper with `@page { size: A4; margin: 18mm 16mm; }`.
- A band of colour to the page's edge: `@page { margin: 16mm 0 }`, `body { padding: 0 18mm }`,
  and on the band `margin: 0 -18mm; padding: 20mm 18mm`.
- Keep things whole with `break-inside: avoid`. Start a page with `class="page-break"`.
- Fill the pages you use. A page and a third of content spread over two looks unfinished: cut
  it to one, or fill the second.
- Word: side-by-side parts (`display: grid` or `flex`) become a borderless table, and a framed
  or coloured box becomes one cell. Use real headings (`h1`–`h3`): they fill the navigation pane.

## Pictures

List them in `images` and use the name as the source. The tool fetches them.

```json
{ "images": { "store": { "query": "sari-sari store counter" }, "logo": { "path": "logo.png" } } }
```

`<img src="store" alt="A corner store" style="width:100%;height:300px;object-fit:cover">`

Inline `<svg>` works for icons and simple drawings.

## What does not work

Scripts, web addresses as pictures, `@import`, web fonts, iframes and forms are removed. Links
(`<a href="https://…">`) stay. In PowerPoint and Word: gradients and drawings become
pictures behind the text, gradient text takes one colour, and shadows, rotation and most
`::before` ornaments are lost. Use borders and flat fills for structure.

## Look, then fix

The result carries a `preview` picture (a deck comes as one sheet of all its slides). Open it
with `vision_analyze` and ask: is anything cut off, overlapping, hard to read, half empty, or
the same on every slide? Then ask: does it show any sign of a template from the list above, and
would it suit another company just as well? Is the largest thing what the reader needs, and does
the page reach its bottom? Fix with `operation: "edit"` and a `patch` of `css` or `html`, and look
again. Do not hand over a design you have not looked at.
