// Headless Chromium: HTML in, a PDF, a picture or the laid-out page out. We drive whatever browser is already installed
// (Chrome / Edge / Brave / Chromium) with `--headless=new --print-to-pdf` — the same
// approach the documents skill already documents — so nothing bundles a ~200MB
// browser and there is no Playwright driver to package into the bun binary.
// `REGENT_CHROMIUM_PATH` overrides discovery.

import { spawn } from "node:child_process";
import { existsSync } from "node:fs";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { err, failure, ok, type Result } from "@shared/kernel/result.ts";
import { lockdown } from "./lockdown.ts";
import type { Authored, PageOptions } from "./types.ts";

// The names rule is half of the lock (see lockdown.ts): no name or address
// resolves, so a page can't reach the network even through a gap in the CSP.
const BASE_FLAGS = [
  "--headless=new",
  "--disable-gpu",
  "--hide-scrollbars",
  "--no-pdf-header-footer",
  // Linux: a locked keyring would open a password window and hold the page up.
  "--password-store=basic",
  "--host-resolver-rules=MAP * ~NOTFOUND",
  // WebRTC needs no name. The page's rules run no script that could use it; this
  // is the second lock on that door (the old name is for older browsers).
  "--webrtc-ip-handling-policy=disable_non_proxied_udp",
  "--force-webrtc-ip-handling-policy=disable_non_proxied_udp",
];
const RENDER_TIMEOUT_MS = 60_000;

/** Locate installed Chromium-family browsers, or a clear typed error. */
function discoverBrowsers(): Result<readonly string[]> {
  const override = process.env.REGENT_CHROMIUM_PATH;
  if (override) {
    return existsSync(override)
      ? ok([override])
      : err(failure("browser-missing", `REGENT_CHROMIUM_PATH does not exist: ${override}`));
  }
  const found = browserCandidates().filter(existsSync);
  return found.length
    ? ok(found)
    : err(
        failure(
          "browser-missing",
          "no Chrome, Edge, Brave or Chromium found — install one or set REGENT_CHROMIUM_PATH to a browser executable",
        ),
      );
}

export function discoverBrowser(): Result<string> {
  const browsers = discoverBrowsers();
  return browsers.ok ? ok(browsers.value[0] as string) : browsers;
}

function browserCandidates(): readonly string[] {
  if (process.platform === "win32") {
    const pf = process.env.PROGRAMFILES ?? "C:\\Program Files";
    const pfx86 = process.env["PROGRAMFILES(X86)"] ?? "C:\\Program Files (x86)";
    const local = process.env.LOCALAPPDATA;
    return [
      // Some Edge installs accept headless args but exit 0 without output.
      `${pf}\\Google\\Chrome\\Application\\chrome.exe`,
      `${pfx86}\\Google\\Chrome\\Application\\chrome.exe`,
      ...(local ? [`${local}\\Google\\Chrome\\Application\\chrome.exe`] : []),
      `${pfx86}\\Microsoft\\Edge\\Application\\msedge.exe`,
      `${pf}\\Microsoft\\Edge\\Application\\msedge.exe`,
      `${pf}\\BraveSoftware\\Brave-Browser\\Application\\brave.exe`,
      ...(local ? [`${local}\\BraveSoftware\\Brave-Browser\\Application\\brave.exe`] : []),
    ];
  }
  if (process.platform === "darwin") {
    return [
      "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
      "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
      "/Applications/Brave Browser.app/Contents/MacOS/Brave Browser",
      "/Applications/Chromium.app/Contents/MacOS/Chromium",
    ];
  }
  return [
    "/usr/bin/google-chrome",
    "/usr/bin/google-chrome-stable",
    "/usr/bin/chromium",
    "/usr/bin/chromium-browser",
    "/usr/bin/brave-browser",
    "/snap/bin/chromium",
  ];
}

/** Print a document to PDF bytes. */
export async function renderPdf(doc: Authored, page?: PageOptions): Promise<Result<Uint8Array>> {
  return headless(lockdown(doc), "pdf", page?.landscape ? ["--landscape"] : []);
}

export interface ShotOptions {
  readonly width?: number;
  readonly height?: number;
}

/** Screenshot a document to PNG bytes, fully headless (no window, no focus steal),
 * so it is safe to run while the user is using the machine. A deck comes out as
 * one contact sheet, two slides across. */
export async function screenshot(doc: Authored, opts?: ShotOptions): Promise<Result<Uint8Array>> {
  const slides = doc.html.match(/<section\b[^>]*\bslide\b/gi)?.length ?? 0;
  // A4 at ~150dpi captures the cover + first content band for a QA glance.
  const width = opts?.width ?? (slides ? 1280 : 1240);
  const height = opts?.height ?? (slides ? 360 * Math.ceil(slides / 2) : 1754);
  return headless(lockdown(doc, slides ? "sheet" : "page"), "png", [
    `--window-size=${width},${height}`,
  ]);
}

/** One headless run of a finished page: its PDF, its picture, or the DOM it ended
 * up with. Pass only what `lockdown` built. */
export async function headless(
  page: string,
  want: "pdf" | "png" | "dom",
  args: readonly string[] = [],
): Promise<Result<Uint8Array>> {
  const browsers = discoverBrowsers();
  if (!browsers.ok) return browsers;

  let dir: string | undefined;
  try {
    dir = await mkdtemp(join(tmpdir(), "regent-render-"));
    const htmlPath = join(dir, "page.html");
    const outPath = join(dir, `out.${want}`);
    await writeFile(htmlPath, page, "utf8");

    const failures: string[] = [];
    for (const [index, browser] of browsers.value.entries()) {
      const launched = await runBrowser(browser, [
        ...BASE_FLAGS,
        ...args,
        ...(want === "pdf" ? [`--print-to-pdf=${outPath}`] : []),
        ...(want === "png" ? [`--screenshot=${outPath}`] : []),
        ...(want === "dom" ? ["--virtual-time-budget=5000", "--dump-dom"] : []),
        `--user-data-dir=${join(dir, `profile-${index}`)}`,
        pathToFileURL(htmlPath).href,
      ]);
      if (!launched.ok) failures.push(launched.error.message);
      else if (want === "dom" && launched.value.length) return ok(new Uint8Array(launched.value));
      else if (existsSync(outPath)) return ok(new Uint8Array(await readFile(outPath)));
      else failures.push(`${browser} exited cleanly but wrote no ${want}`);
    }
    return err(failure("render-empty", failures.join("; ")));
  } catch (cause) {
    return err(failure("render-failed", "the browser could not render the document", cause));
  } finally {
    if (dir) await rm(dir, { recursive: true, force: true }).catch(() => undefined);
  }
}

function runBrowser(exe: string, args: readonly string[]): Promise<Result<Buffer>> {
  return new Promise((resolve) => {
    const child = spawn(exe, [...args], { stdio: ["ignore", "pipe", "pipe"] });
    const stdout: Buffer[] = [];
    let stderr = "";
    child.stdout?.on("data", (chunk) => stdout.push(chunk));
    child.stderr?.on("data", (chunk) => {
      stderr += String(chunk);
    });
    const timer = setTimeout(() => {
      child.kill();
      resolve(err(failure("browser-timeout", `browser render exceeded ${RENDER_TIMEOUT_MS}ms`)));
    }, RENDER_TIMEOUT_MS);
    child.on("error", (cause) => {
      clearTimeout(timer);
      resolve(err(failure("browser-spawn-failed", `cannot launch ${exe}`, cause)));
    });
    // "close", not "exit": the page's text may still be in the pipe at exit.
    child.on("close", (code) => {
      clearTimeout(timer);
      if (code === 0) return resolve(ok(Buffer.concat(stdout)));
      resolve(err(failure("browser-failed", `browser exited ${code}: ${stderr.slice(0, 500)}`)));
    });
  });
}
