// What a model writes may repeat text from a web page, so every document is
// treated as hostile. Each attack below runs in the real browser: nothing may
// run, load, leave the page, or reach the little server that counts visits.

import { afterAll, beforeAll, describe, expect, test } from "bun:test";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { discoverBrowser, headless, renderPdf, screenshot } from "./browser.ts";
import { lockdown } from "./lockdown.ts";

const hasBrowser = discoverBrowser().ok;
const PNG = Buffer.from(
  "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8Dwn4EIAA5iAgFyF5W7AAAAAElFTkSuQmCC",
  "base64",
);

let visits: string[] = [];
let server: ReturnType<typeof Bun.serve>;
let dir = "";
let site = "";
let file = "";

beforeAll(async () => {
  server = Bun.serve({
    port: 0,
    hostname: "127.0.0.1",
    fetch(request) {
      visits.push(new URL(request.url).pathname);
      return new Response(PNG, { headers: { "content-type": "image/png" } });
    },
  });
  site = `http://127.0.0.1:${server.port}`;
  dir = await mkdtemp(join(tmpdir(), "regent-lock-"));
  await writeFile(join(dir, "private.png"), PNG);
  await writeFile(join(dir, "other.html"), "<title>x</title>MOVED");
  file = pathToFileURL(join(dir, "private.png")).href;
});
afterAll(async () => {
  server.stop(true);
  await rm(dir, { recursive: true, force: true });
});

const PWN = "document.body.append('PWN'+'ED')";
/** The page as the browser ends up showing it. The network rule is switched off (the
 * last flag wins), so the page's own lock has to hold alone. */
async function shown(page: string, flags = ["--host-resolver-rules="]): Promise<string> {
  const dom = await headless(page, "dom", flags);
  if (!dom.ok) throw new Error(dom.error.message);
  return Buffer.from(dom.value).toString("utf8");
}

const attacks: Record<string, () => { html: string; css?: string }> = {
  script: () => ({ html: `<script>${PWN}</script>` }),
  "script in head": () => ({ html: `<html><head><script>${PWN}</script></head><body>` }),
  onerror: () => ({ html: `<img src="x" onerror="${PWN}"><svg onload="${PWN}"></svg>` }),
  "web image": () => ({ html: `<img src="${site}/img.png">` }),
  "file image": () => ({ html: `<img src="${file}">` }),
  "meta refresh": () => ({ html: `<meta http-equiv="refresh" content="0;url=${dir}/other.html">` }),
  "base and links": () => ({
    html: `<base href="${site}/"><link rel="stylesheet" href="a.css"><link rel="prefetch" href="b">`,
  }),
  "closed style in css": () => ({
    html: "",
    css: `</style><script>${PWN}</script><img src=${site}/a>`,
  }),
  iframe: () => ({
    html: `<iframe src="${site}/f"></iframe><iframe srcdoc="<script>1</script>"></iframe>`,
  }),
  object: () => ({ html: `<object data="${site}/o"></object><embed src="${site}/e">` }),
  "svg with script": () => ({
    html: `<svg><script>${PWN}</script><image href="${site}/s.png"/><use href="${site}/u#a"/><foreignObject><iframe src="${site}/i"></iframe></foreignObject></svg>`,
  }),
  "css url and import": () => ({
    html: `<p style="background:url(${site}/inline.png)">.</p>`,
    css: `@import "${site}/i.css"; @font-face{font-family:q;src:url(${site}/q.woff)} body{font-family:q;background:url(${site}/b.png)} html{background:u\\72l(${file})}`,
  }),
  "form and javascript link": () => ({
    html: `<form action="${site}/form"><button autofocus>go</button></form><a href="javascript:${PWN}">x</a><a href="${file}">y</a>`,
  }),
};

describe.if(hasBrowser)("lockdown", () => {
  test("the probe works: an unlocked page does run and does phone home", async () => {
    visits = [];
    const raw = `<!doctype html><body><script>${PWN}</script><img src="${site}/open.png">`;
    expect(await shown(raw)).toContain("PWNED");
    expect(visits).toContain("/open.png");
    visits = [];
    await shown(raw, []);
    expect(visits).toEqual([]); // the network rule alone stops it too
  }, 70_000);

  for (const [name, attack] of Object.entries(attacks)) {
    test(`blocks: ${name}`, async () => {
      visits = [];
      const { html, css } = attack();
      const dom = await shown(lockdown({ html: `${html}<p>SAFE</p>`, ...(css ? { css } : {}) }));
      const body = dom.slice(dom.indexOf("<body"));
      expect(body).toContain("SAFE");
      expect(body).not.toContain("PWNED");
      expect(body).not.toMatch(
        /<(script|iframe|object|embed|form|base|link|meta|foreignObject)\b/i,
      );
      expect(body).not.toMatch(/\son\w+=|javascript:|file:/i);
      expect(visits).toEqual([]);
    }, 70_000);
  }

  test("the design survives: styles, classes, svg, web links and named pictures", async () => {
    const dom = await shown(
      lockdown({
        html: `<html lang="tl"><head><style>.a{color:red}</style></head><body class="b"><section class="slide a" style="margin:0"><a href="https://example.com/x">l</a><svg viewBox="0 0 9 9"><path d="M0 0h9" stroke-width="2"/></svg><img src="hero" alt="h"><table><tr><td colspan="2">c</td></tr></table></section>`,
        css: ".z{top:0}",
        images: { hero: "data:image/png;base64,AAAA" },
      }),
    );
    for (const part of [
      'lang="tl"',
      ".a{color:red}",
      ".z{top:0}",
      '<body class="b">',
      '<section class="slide a" style="margin:0">',
      'href="https://example.com/x"',
      'viewBox="0 0 9 9"',
      'stroke-width="2"',
      'src="data:image/png;base64,AAAA"',
      'colspan="2"',
    ])
      expect(dom).toContain(part);
  }, 70_000);

  // The full-HTML hatch: the printed file itself, not only the page.
  test("the PDF and the preview go through the lock", async () => {
    visits = [];
    const html = `<!doctype html><html><head><meta http-equiv="refresh" content="0;url=${site}/away"></head><body><h1>Kept</h1><img src="${site}/p.png"><script>fetch("${site}/x")</script></body></html>`;
    const pdf = await renderPdf({ html });
    const shot = await screenshot({ html });
    expect(pdf.ok && shot.ok).toBe(true);
    expect(visits).toEqual([]);
  }, 70_000);
});
