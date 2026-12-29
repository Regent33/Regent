// Slides designed in HTML become native PowerPoint objects at the place the browser
// gave them. The deck is written uncompressed, so its XML can be read as is.

import { describe, expect, test } from "bun:test";
import { discoverBrowser } from "./browser.ts";
import { measure } from "./measure.ts";
import { dispatch } from "./renderCommand.ts";

const PNG =
  "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8Dwn4EIAA5iAgFyF5W7AAAAAElFTkSuQmCC";
const css = `:root{--bg:#112233;--accent:#CC0044}
.box{position:absolute;left:100px;top:200px;width:300px;height:150px;background:#CC0044;border-radius:12px}
.dot{position:absolute;left:600px;top:200px;width:80px;height:80px;border-radius:50%;background:#00AA88}
.ghost{position:absolute;left:600px;top:400px;margin:0;opacity:.25;color:#fff}
.grad{position:absolute;left:0;top:600px;width:400px;height:60px;background:linear-gradient(#000,#fff)}
.mid{position:absolute;left:800px;top:100px;width:200px;height:100px;display:flex;align-items:center;justify-content:center;line-height:20px}`;
const html = `
<section class="slide" data-notes="Say hello"><h1>Title <b>bold</b></h1>
  <div class="box"></div><div class="dot"></div><p class="ghost">faint</p><div class="grad"></div>
  <div class="mid">middle</div><img src="logo" alt="Our logo" style="width:50px;height:50px"></section>
<section class="slide"><ul><li>One<ul><li>Inner</li></ul></li></ul><ol start="4"><li>Four</li></ol>
  <p>See <a href="https://example.com/a">the site</a> or <a href="file:///C:/x">not this</a></p>
  <div data-chart='{"kind":"bar","series":[{"name":"S","labels":["a","b"],"values":[1,2]}]}' style="height:200px"></div>
  <div data-chart='{"broken' style="height:20px"></div></section>`;

describe.if(discoverBrowser().ok)("html deck", () => {
  test("shapes, text, picture, chart, notes and link are native and in place", async () => {
    const made = await dispatch({ kind: "pptx", html, css, images: { logo: PNG } });
    if (!made.ok) throw new Error(made.error.message);
    const xml = Buffer.from(made.bytes, "base64").toString("utf8");
    const emu = (px: number) => Math.round(px * 9525);
    // The box, exactly where the browser put it (1px = 9525 EMU).
    expect(xml).toContain(
      `<a:off x="${emu(100)}" y="${emu(200)}"/><a:ext cx="${emu(300)}" cy="${emu(150)}"/>`,
    );
    for (const part of [
      'prst="roundRect"',
      'prst="ellipse"',
      "CC0044",
      "112233", // the slide's own background
      "<a:t>Title </a:t>",
      "<a:t>bold</a:t>",
      'descr="Our logo"',
      "Say hello",
      "https://example.com/a",
      '<a:buAutoNum type="arabicPeriod" startAt="4"/>',
      "ppt/charts/chart",
      '<a:alpha val="25000"/>',
    ])
      expect(xml).toContain(part);
    expect(xml).not.toContain("C:/x");
    expect(xml.match(/<p:sld /g)?.length).toBe(2);
  }, 70_000);

  test("text centred by flex is measured where its line is, not where its box is", async () => {
    const found = await measure({ html, css, images: { logo: PNG } }, "slides");
    if (!found.ok) throw new Error(found.error.message);
    const middle = found.value.pages[0]?.blocks.find(
      (b) => b.kind === "text" && b.runs[0]?.text === "middle",
    );
    expect(middle).toMatchObject({ align: "center", x: 800, w: 200, y: 140, h: 20 });
  }, 70_000);

  test("HTML without a slide is a clear error", async () => {
    const made = await dispatch({ kind: "pptx", html: "<p>slide</p>" });
    expect(made.ok ? "" : made.error.kind).toBe("no-slides");
  }, 70_000);
});
