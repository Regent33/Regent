// A page designed in HTML, measured for Word: what `flow_docx.rs` in regent-tools gets.

import { describe, expect, test } from "bun:test";
import { discoverBrowser } from "./browser.ts";
import { measure } from "./measure.ts";
import type { Block, TableBlock, TextBlock } from "./measured.ts";

const css = `@page{size:Letter;margin:1in}
body{font:16px/24px Arial;padding:0}
.two{display:grid;grid-template-columns:200px 1fr;gap:24px}
.card{border:2px solid #CC0044;background:#FFEEDD;padding:12px;margin-top:30px}
.next{break-before:page}`;
const html = `<h1>Report</h1>
<div class="two"><div><p>Side</p></div><div><p>Main part</p></div></div>
<div class="card"><p>Framed</p></div>
<ol start="3" style="list-style-type:lower-alpha"><li>Third</li><li>Fourth</li></ol><ul><li>Dot</li></ul>
<table><tr><th colspan="2">Wide</th></tr><tr><td>a</td><td>b</td></tr></table>
<div data-chart='{"kind":"bar","series":[{"name":"S","labels":["a","b"],"values":[1,2]}]}' style="height:200px"></div>
<h2 class="next">Next page</h2>`;

const said = (b: Block | undefined) =>
  b?.kind === "text" ? b.runs.map((r) => r.text).join("") : "";

describe.if(discoverBrowser().ok)("html for Word", () => {
  test("code keeps its lines, and a raised number stays raised", async () => {
    const page =
      '<pre>one\n  two\n</pre><p style="font-size:20px">10<sup>6</sup> H<sub>2</sub>O<br></p>';
    const found = await measure({ html: page }, "flow");
    if (!found.ok) throw new Error(found.error.message);
    const [code, sum] = (found.value.pages[0]?.blocks ?? []).filter((b) => b.kind === "text");
    expect(code?.runs.map((r) => (r.br ? "⏎" : r.text))).toEqual(["one", "⏎", "  two"]);
    expect(code?.runs[0]?.font).toBe("Consolas"); // the page only says "monospace"
    expect(sum?.runs.map((r) => [r.text, r.shift, r.size])).toEqual([
      ["10", null, 20],
      ["6", "super", 20], // Office makes it small itself
      [" H", null, 20],
      ["2", "sub", 20],
      ["O", null, 20],
    ]);
  }, 70_000);

  test("paper, columns, frames, lists, tables, charts and page breaks", async () => {
    const found = await measure({ html, css }, "flow");
    if (!found.ok) throw new Error(found.error.message);
    const { paper, pages } = found.value;
    expect(paper).toEqual({ w: 816, h: 1056, margins: [96, 96, 96, 96] });
    const blocks = pages[0]?.blocks ?? [];
    const texts = blocks.filter((b): b is TextBlock => b.kind === "text");
    const [two, card, table] = blocks.filter((b): b is TableBlock => b.kind === "table");

    expect(texts.map((t) => [t.tag, said(t)])).toEqual([
      ["h1", "Report"],
      ["li", "Third"],
      ["li", "Fourth"],
      ["li", "Dot"],
      ["h2", "Next page"],
    ]);
    // Side by side becomes one row that fills the text width (816 − 2 × 96).
    expect(two?.rows[0]?.map((c) => said(c.blocks[0])).filter(Boolean)).toEqual([
      "Side",
      "Main part",
    ]);
    expect(two?.widths.reduce((a, b) => a + b, 0)).toBeCloseTo(624, 0);
    // A framed box keeps its colour and its lines, and the gap the eye sees above it.
    expect(card?.rows[0]?.[0]).toMatchObject({ shade: "FFEEDD" });
    expect(card?.rows[0]?.[0]?.edges[0]).toEqual({ color: "CC0044", width: 2 });
    expect(card?.before).toBeCloseTo(30, 0);
    expect(table?.rows.map((r) => r.map((c) => c.span))).toEqual([[2], [1, 1]]);

    expect(texts[1]?.list).toMatchObject({ style: "lower-alpha", index: 3 });
    expect(texts[2]?.list).toMatchObject({ index: 4, id: texts[1]?.list?.id });
    expect(texts[3]?.list?.id).toBe(0);
    // Word gets a chart as a picture.
    const chart = blocks.find((b) => b.kind === "image");
    expect(chart?.kind === "image" ? chart.src.slice(0, 11) : "").toBe("data:image/");
    expect(texts[4]?.pageBreak).toBe(true);
    expect(texts[0]?.pageBreak).toBe(false);
  }, 70_000);
});
