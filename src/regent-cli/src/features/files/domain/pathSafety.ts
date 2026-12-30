// Whether a path from chat may be opened, or only shown in its folder. Never
// launch a program from a link: executables and scripts (by extension or
// Windows PATHEXT, or a Unix executable bit), folders, and Regent's own sealed
// files are revealed, never opened. Mirrors the Desktop shell's chat_paths.rs.

/** Extensions Windows (or a script host) would run rather than show: the same
 * list as the App's (src-tauri/src/chat_paths/safety.rs), and a test holds it to that. */
export const RUNS = new Set([
  ...["exe", "msi", "msp", "mst", "bat", "cmd", "com", "scr", "pif", "cpl", "ps1", "psm1"],
  ...["psd1", "ps1xml", "psc1", "vbs", "vbe", "vb", "js", "jse", "wsf", "wsh", "ws", "wsc"],
  ...["hta", "lnk", "url", "website", "reg", "jar", "appref-ms", "application", "gadget"],
  ...["msc", "scf", "inf", "ins", "isp", "sct", "shb", "shs", "chm", "hlp", "xbap", "xll"],
  ...["library-ms", "settingcontent-ms", "search-ms", "searchconnector-ms", "diagcab"],
  ...["theme", "themepack", "rdp", "ica", "appx", "appxbundle", "msix", "msixbundle", "iso"],
  ...["img", "vhd", "vhdx", "py", "pyw", "pyz", "pl", "rb", "sh", "bash", "zsh", "fish"],
  ...["command", "tool", "app", "pkg", "dmg", "deb", "rpm", "appimage", "run", "desktop"],
  ...["docm", "dotm", "xlsm", "xltm", "xlam", "pptm", "potm", "ppam", "sldm"],
  ...["pyc", "pyo", "pyzw", "jnlp", "doc", "dot", "xls", "xlt", "xla", "xlsb", "xlw", "ppt"],
  ...["pot", "pps", "ppa", "vsto", "slk", "iqy", "oqy", "rqy", "dqy", "udl", "odc", "accdb"],
  ...["accde", "accda", "mdb", "mde", "ade", "adp", "wim"],
]);

/** The parts of a Regent home tools may use; everything else there is sealed. */
const OPEN = new Set(["artifacts", "attachments", "logs"]);

export type Opening = "open" | "folder" | "program" | "sealed";

const segments = (p: string): string[] => p.replace(/\\/g, "/").split("/");

export function runsWhenOpened(
  path: string,
  facts: { readonly pathext?: string; readonly executableBit?: boolean },
): boolean {
  const name = segments(path).at(-1) ?? "";
  const dot = name.lastIndexOf(".");
  const ext = dot > 0 ? name.slice(dot + 1).toLowerCase() : "";
  const listed = (facts.pathext ?? "")
    .split(";")
    .some((e) => e.trim().replace(/^\./, "").toLowerCase() === ext);
  return (ext !== "" && (RUNS.has(ext) || listed)) || facts.executableBit === true;
}

/** Inside a Regent home (`regentHome`, any `.regent` folder, any profile under
 * `.regent-profiles`) but outside artifacts, attachments and logs. */
export function sealed(path: string, regentHome?: string): boolean {
  const parts = segments(path);
  const fold = (s: string) => s.toLowerCase();
  const home = regentHome === undefined ? undefined : fold(segments(regentHome).join("/"));
  // Outermost first: `.regent/artifacts/p/.regent/x` belongs to the outer home.
  for (let i = 0; i < parts.length - 1; i++) {
    const name = fold(parts[i] ?? "");
    const isHome =
      name === ".regent" ||
      (i > 0 && fold(parts[i - 1] ?? "") === ".regent-profiles") ||
      (home !== undefined && fold(parts.slice(0, i + 1).join("/")) === home.replace(/\/+$/, ""));
    if (isHome) return !OPEN.has(fold(parts[i + 1] ?? ""));
  }
  return false;
}

export function opening(
  path: string,
  facts: {
    readonly dir: boolean;
    readonly pathext?: string;
    readonly executableBit?: boolean;
    readonly regentHome?: string;
  },
): Opening {
  if (facts.dir) return "folder";
  if (runsWhenOpened(path, facts)) return "program";
  return sealed(path, facts.regentHome) ? "sealed" : "open";
}
