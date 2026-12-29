// Finds file paths in model text so a UI can link the ones that exist:
// Windows (C:\…), home (~/…), POSIX (/a/b) and workspace-relative (src/a.ts,
// ./notes.md). Pure and I/O-free: it only proposes candidates, and the caller
// links one only after checking that it exists. Never guess.
// Twin: src/regent-app/Desktop/shared/kernel/pathDetect.ts — keep identical.

export interface PathMatch {
  readonly start: number;
  readonly end: number;
  /** Always `text.slice(start, end)`. */
  readonly path: string;
}

/** URLs are never paths (https://…/a.pdf, file:///C:/…, www.…). */
const URL_SPAN = /\b[a-z][a-z0-9+.-]*:\/\/[^\s<>"'`]*|\bwww\.[^\s<>"'`]+|\bmailto:[^\s<>"'`]+/gi;
const IS_URL = new RegExp(URL_SPAN.source, "i");
/** No path here holds these: Windows forbids most; quotes and backticks delimit. */
const STOP_CHARS = /[\s<>"|?*`]/;
/** Control characters end a path too, so none can ride into a terminal link. */
const STOP = { test: (c: string): boolean => STOP_CHARS.test(c) || c < " " || c === "\u007f" };
/** What may sit right before a path. */
const BEFORE = /[\s([{<"'`,;=*]/;
const ROOTED = /^(?:[A-Za-z]:[\\/]|~[\\/]|\.{1,2}[\\/])/;
const SPACED = /^(?:[A-Za-z]:[\\/]|~[\\/]|\/[^\s/])/;
const FILE_LIKE = /\.[A-Za-z][A-Za-z0-9_-]{0,9}$/;
const TRAILING = /[\s.,;:!?'"*\]}>]+$/;
const LINE_COL = /:\d+(?::\d+)?$/;
const QUOTED = /(["'`])([^"'`\n]+)\1/g;
const MAX_PATH = 1024;

const lastSegment = (p: string): string =>
  p.slice(Math.max(p.lastIndexOf("/"), p.lastIndexOf("\\")) + 1);
const hasSeparator = (p: string): boolean => /[\\/]/.test(p);
const fileLike = (p: string): boolean => FILE_LIKE.test(lastSegment(p));

/** Drop what follows a path in prose: punctuation, an unmatched `)`, `:12:3`. */
function trimEnd(p: string): string {
  let out = p;
  for (;;) {
    const before = out;
    out = out.replace(LINE_COL, "").replace(TRAILING, "");
    if (out.endsWith(")") && out.split(")").length > out.split("(").length) out = out.slice(0, -1);
    if (out === before) return out;
  }
}

/** Worth a stat: absolute, home, ./ or ../, or relative naming a file or a
 * folder ("and/or" and "1/2" do neither). Network paths never: a stat on
 * \\host\share would authenticate to that host. */
function plausible(p: string): boolean {
  if (p.length > MAX_PATH || /^(?:\\\\|\/\/)/.test(p)) return false;
  if (ROOTED.test(p)) return true;
  if (p.startsWith("/")) return /^\/[^\s/]+\/[^\s/]/.test(p);
  return hasSeparator(p) && (fileLike(p) || /[\\/]$/.test(p));
}

/** Where a path starting at `from` ends. A space continues an absolute path
 * only while the path so far ends in a folder name and the next word goes on
 * with a separator or names a file. ponytail: one word of lookahead, so
 * "C:\x\my long name.txt" needs quotes or backticks to link. */
function extend(text: string, from: number, blocked: Uint8Array, spaces: boolean): number {
  const word = (at: number): number => {
    let k = at;
    while (k < text.length && blocked[k] !== 1 && !STOP.test(text.charAt(k))) k++;
    return k;
  };
  let j = word(from);
  while (spaces && text.charAt(j) === " ") {
    const segment = lastSegment(text.slice(from, j));
    if (segment === "" || fileLike(segment) || /[.,;:!?)]$/.test(segment)) break;
    const k = word(j + 1);
    const next = trimEnd(text.slice(j + 1, k));
    if (next === "" || !(hasSeparator(next) || fileLike(next))) break;
    j = k;
  }
  return j;
}

/** A code span that is a path as a whole (spaces allowed when absolute). */
function wholeSpan(text: string): PathMatch | undefined {
  const lead = text.length - text.trimStart().length;
  const path = trimEnd(text.trim());
  if (path === "" || [...path].some((c) => c !== " " && STOP.test(c)) || IS_URL.test(path)) {
    return undefined;
  }
  const ok = /\s/.test(path)
    ? SPACED.test(path) && !/^\/[^/]*$/.test(path)
    : plausible(path) || (fileLike(path) && !/[(){}=;,]/.test(path));
  return ok && path.length <= MAX_PATH ? { start: lead, end: lead + path.length, path } : undefined;
}

export function findPaths(
  text: string,
  options: { readonly codeSpan?: boolean } = {},
): PathMatch[] {
  if (options.codeSpan === true) {
    const whole = wholeSpan(text);
    if (whole !== undefined) return [whole];
  }
  const blocked = new Uint8Array(text.length);
  for (const m of text.matchAll(URL_SPAN)) blocked.fill(1, m.index, m.index + m[0].length);
  const found: PathMatch[] = [];

  QUOTED.lastIndex = 0;
  for (let m = QUOTED.exec(text); m !== null; m = QUOTED.exec(text)) {
    const at = m.index;
    const inner = m[2] ?? "";
    const path = trimEnd(inner);
    const quoteOk = at === 0 || BEFORE.test(text.charAt(at - 1));
    const spaced = /\s/.test(path);
    const ok =
      quoteOk &&
      blocked[at + 1] !== 1 &&
      !/^\s/.test(inner) &&
      path !== "" &&
      (spaced ? SPACED.test(path) : plausible(path) || (m[1] === "`" && fileLike(path)));
    if (!ok) {
      QUOTED.lastIndex = at + 1; // an apostrophe, not a quote: look again from here
      continue;
    }
    found.push({ start: at + 1, end: at + 1 + path.length, path });
    blocked.fill(1, at, at + m[0].length);
  }

  let i = 0;
  while (i < text.length) {
    const boundary = i === 0 || BEFORE.test(text.charAt(i - 1));
    if (blocked[i] === 1 || !boundary || STOP.test(text.charAt(i))) {
      i++;
      continue;
    }
    const end = extend(text, i, blocked, SPACED.test(text.slice(i, i + 3)));
    const path = trimEnd(text.slice(i, end));
    if (path !== "" && plausible(path)) {
      found.push({ start: i, end: i + path.length, path });
      i = end;
    } else {
      i++;
    }
  }
  return found.sort((a, b) => a.start - b.start);
}

/** Absolute or home: needs no workspace to resolve. */
export function isRooted(path: string): boolean {
  return /^(?:[A-Za-z]:[\\/]|~[\\/]|\/)/.test(path);
}
