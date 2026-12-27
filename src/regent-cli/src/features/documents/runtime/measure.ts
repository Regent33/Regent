// Model HTML + CSS → the layout Chromium gave it (`Measured`), for the Office writers.

import { err, failure, ok, type Result } from "@shared/kernel/result.ts";
import { headless } from "./browser.ts";
import { lockdown } from "./lockdown.ts";
import type { Measured, Mode } from "./measured.ts";
import { drawCharts } from "./pageCharts.ts";
import { pageLayout, pagePaper } from "./pageLayout.ts";
import { pageRaster } from "./pageRaster.ts";
import { measurePage } from "./pageScript.ts";
import { pageStyle } from "./pageStyle.ts";
import type { Authored } from "./types.ts";

export async function measure(doc: Authored, mode: Mode): Promise<Result<Measured>> {
  const flow = mode === "flow";
  // The answer replaces the whole page and sits under this render's own key, so no
  // text in the document can pass for it.
  const script = `
    const answer = (value) => {
      const out = document.createElement("script");
      out.type = "application/json";
      out.id = KEY;
      out.textContent = JSON.stringify(value).replace(/</g, "\\\\u003c");
      document.documentElement.replaceChildren(out);
    };
    addEventListener("load", async () => {
      try {
        await document.fonts.ready;
        const paper = ${flow ? `(${pagePaper.toString()})()` : "null"};
        ${flow ? `(${drawCharts.toString()})();` : ""}
        const style = (${pageStyle.toString()})("${mode}");
        const layout = (${pageLayout.toString()})("${mode}", style);
        const raster = (${pageRaster.toString()})();
        answer(await (${measurePage.toString()})("${mode}", style, layout, raster, paper));
      } catch (error) {
        answer({ error: String(error) });
      }
    });`;
  const key = crypto.randomUUID().replace(/-/g, "");
  const dom = await headless(lockdown(doc, "measure", script, key), "dom", [
    "--window-size=1280,720",
  ]);
  if (!dom.ok) return dom;
  const page = Buffer.from(dom.value).toString("utf8");
  const json = page.split(`id="${key}">`)[1]?.split("</script>")[0];
  if (!json) return err(failure("measure-empty", "the browser gave no layout back"));
  const found = JSON.parse(json) as Measured & { readonly error?: string };
  if (found.error) return err(failure("measure-failed", `cannot lay it out: ${found.error}`));
  return ok(found);
}
