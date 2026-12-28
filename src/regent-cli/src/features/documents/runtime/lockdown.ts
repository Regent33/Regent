// The locked page every document is rendered in. A document may repeat text from
// a web page, so its markup is treated as hostile: no script, no network, no local
// files, no navigation. Four things hold that, and each stands on its own:
//  • the markup never reaches the page as markup. It travels as a string inside
//    our own script, and `sanitize` rebuilds only what its allowlist names;
//  • a CSP: no script but ours (a nonce per render), no fetches, images and fonts
//    only as data: URIs (this also stops file:// pictures and CSS url()/@import);
//  • `--host-resolver-rules` in browser.ts: no address resolves at all;
//  • our script failing leaves an empty page, never an unlocked one.

import BASE_CSS from "./base.css" with { type: "text" };
import { drawCharts } from "./pageCharts.ts";
import { sanitize } from "./pageSanitize.ts";
import type { Authored } from "./types.ts";

/** What the page is for: printing or a picture (`page`), a picture of a whole deck
 * (`sheet`), or measuring for Office (`measure`, which draws no charts itself). */
export type View = "page" | "sheet" | "measure";

const SHEET_CSS =
  "html{background:#777!important}body{margin:0!important;padding:0!important;display:grid!important;" +
  "grid-template-columns:repeat(2,1280px)!important;zoom:.5!important}";

export function lockdown(
  doc: Authored,
  view: View = "page",
  /** Our own script to run once the document is in place; it knows `nonce` as `KEY`. */
  then = "",
  nonce: string = crypto.randomUUID().replace(/-/g, ""),
): string {
  const policy =
    "default-src 'none'; img-src data:; font-src data:; style-src 'unsafe-inline'; " +
    `script-src 'nonce-${nonce}'; base-uri 'none'; form-action 'none'`;
  // A full HTML document owns its whole look; the base would restyle it.
  const own = view === "page" && /<!doctype|<html[\s>]/i.test(doc.html);
  const css = `${doc.css ?? ""}${view === "sheet" ? SHEET_CSS : ""}`;
  const source = JSON.stringify({ html: doc.html, css, images: doc.images ?? {} });
  const charts = view === "measure" ? "" : `(${drawCharts.toString()})();`;
  return (
    `<!doctype html><html><head><meta charset="utf-8">` +
    `<meta http-equiv="Content-Security-Policy" content="${policy}">` +
    `<style>${own ? "" : BASE_CSS}</style></head><body>` +
    `<script nonce="${nonce}">{const KEY="${nonce}";document.currentScript.remove();` +
    `(${sanitize.toString()})(${source.replace(/</g, "\\u003c")});${charts}${then}}</script>` +
    `</body></html>`
  );
}
