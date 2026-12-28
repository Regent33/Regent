// The rules behind a chat path link, kept pure so they're tested directly:
// which gesture activates it, whether the explorer can show it, and the
// Markdown escape that would otherwise mangle a Windows path before it is
// even detected.
import { findPaths } from "@/shared/kernel/pathDetect";

interface ModifierKeys {
  readonly ctrlKey: boolean;
  readonly metaKey: boolean;
  readonly altKey?: boolean;
}

export const IS_MAC =
  typeof navigator !== "undefined" && /Mac|iPhone|iPad/.test(navigator.platform || navigator.userAgent);

/** Ctrl+click (Cmd+click on macOS) — a plain click stays a text selection. */
export function isLinkGesture(e: ModifierKeys, mac: boolean = IS_MAC): boolean {
  return mac ? e.metaKey : e.ctrlKey;
}

/** Alt+click (Option+click on macOS): open it in the panel beside the chat. */
export function isBesideGesture(e: ModifierKeys): boolean {
  return e.altKey === true && !e.ctrlKey && !e.metaKey;
}

/** `\\?\C:\x` → `C:\x`: the deacon may hand back a canonical (verbatim) root. */
const plain = (p: string): string => (/^\\\\\?\\(?!UNC\\)/.test(p) ? p.slice(4) : p);

/** `path` relative to `root` with `/` separators, or undefined when it lies
 * outside (or IS the root). Windows paths compare case-insensitively. */
export function relativeInside(path: string, root: string): string | undefined {
  const a = plain(path).replace(/\\/g, "/");
  const b = plain(root).replace(/\\/g, "/").replace(/\/+$/, "");
  const windows = /^[A-Za-z]:/.test(a);
  const fold = (s: string) => (windows ? s.toLowerCase() : s);
  if (b === "" || !fold(a).startsWith(`${fold(b)}/`)) return undefined;
  const rel = a.slice(b.length + 1).replace(/\/+$/, "");
  return rel === "" ? undefined : rel;
}

export interface Activation {
  /** Workspace-relative path the explorer navigates to and highlights. */
  readonly rel?: string;
  /** Reveal in Explorer/Finder instead (the file is outside the explorer). */
  readonly osReveal: boolean;
}

/** Where Ctrl+click redirects: the Desktop's own explorer when it shows the
 * file's workspace, else the OS file manager. Opening is decided in Rust. */
export function planActivation(path: string, explorerRoot: string | undefined): Activation {
  const rel = explorerRoot === undefined ? undefined : relativeInside(path, explorerRoot);
  return rel === undefined ? { osReveal: true } : { rel, osReveal: false };
}

/** CommonMark drops a backslash before punctuation, so `C:\me\.regent` in
 * prose rendered as `C:\me.regent` — wrong on screen and unlinkable. Escape
 * those backslashes inside detected Windows/home paths, outside code. */
export function keepPathBackslashes(markdown: string): string {
  return markdown
    .split(/(```[\s\S]*?(?:```|$)|~~~[\s\S]*?(?:~~~|$)|`[^`\n]*`)/)
    .map((chunk, i) => (i % 2 === 1 ? chunk : protect(chunk)))
    .join("");
}

function protect(prose: string): string {
  let out = "";
  let last = 0;
  for (const m of findPaths(prose)) {
    if (!m.path.includes("\\") || m.path.includes("\\\\")) continue;
    out += prose.slice(last, m.start) + m.path.replace(/\\(?=[!-/:-@[-`{-~])/g, "\\\\");
    last = m.end;
  }
  return out + prose.slice(last);
}
