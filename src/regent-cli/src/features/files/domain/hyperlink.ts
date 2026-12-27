// OSC 8 terminal hyperlinks: Ctrl+click in Windows Terminal (and the other
// terminals that speak it) opens the target. Pure; the env comes in.

type Env = Readonly<Record<string, string | undefined>>;

/** `C:\a b\c.pdf` → `file:///C:/a%20b/c.pdf`. */
export function fileUrl(abs: string): string {
  const path = abs
    .replace(/\\/g, "/")
    .split("/")
    .map((s) => (/^[A-Za-z]:$/.test(s) ? s : encodeURIComponent(s)))
    .join("/");
  return `file://${path.startsWith("/") ? "" : "/"}${path}`;
}

/** `text`, linked to `url` (ST-terminated, which Ink keeps intact). */
export const osc8 = (url: string, text: string): string =>
  `\u001b]8;;${url}\u001b\\${text}\u001b]8;;\u001b\\`;

const PROGRAMS = new Set(["vscode", "iTerm.app", "WezTerm", "ghostty", "Hyper", "Tabby", "rio"]);

/** Whether this terminal renders OSC 8. Unknown means no: an unsupported
 * terminal would at best drop it and at worst print the escape. */
export function hyperlinksSupported(env: Env, isTTY: boolean): boolean {
  const force = env.FORCE_HYPERLINK;
  if (force !== undefined) return force !== "0" && force !== "false";
  if (!isTTY || env.CI !== undefined || env.TERM === "dumb") return false;
  if (env.WT_SESSION !== undefined) return true;
  if (PROGRAMS.has(env.TERM_PROGRAM ?? "")) return true;
  if (env.KITTY_WINDOW_ID !== undefined || env.KONSOLE_VERSION !== undefined) return true;
  if (Number(env.VTE_VERSION ?? 0) >= 5000) return true;
  return /^(?:xterm-kitty|alacritty|foot|wezterm|xterm-ghostty)/.test(env.TERM ?? "");
}
