// What Setup knows: which flow it is in, which screen it shows, what was chosen
// and how far each stage is. App.tsx holds it; nothing here does anything.

/** Which flow this binary is running. The Rust side routes on its own exe name
 *  and tells us at startup. See src-tauri/src/lib.rs. */
export type Mode = "install" | "uninstall";

export type Screen =
  | "welcome"
  | "license"
  | "location"
  | "confirm"
  | "progress"
  | "finish"
  | "removed"
  | "failure";

export interface InstallOptions {
  /** Where the Regent app and binaries land. */
  installDir: string;
  addToPath: boolean;
  desktopShortcut: boolean;
}

export type StageStatus = "pending" | "running" | "done" | "failed";

export interface Stage {
  readonly id: string;
  readonly label: string;
  /** What it is for, in a few words. */
  readonly hint: string;
  status: StageStatus;
}

/** One stage per install-script run. Removing touches the same three things,
 *  so the words name what is affected, not the direction. */
const STAGES: readonly Omit<Stage, "status">[] = [
  { id: "core", label: "Regent's engine", hint: "Does the thinking, and answers the regent command" },
  { id: "app", label: "The Regent app", hint: "The window you talk to Regent in" },
  { id: "wire", label: "Shortcuts and settings", hint: "So you, and your computer, can find it" },
];

/** In the order the Rust side runs them, so they finish top to bottom. Removing
 *  takes the app away before the engine it depends on. */
export const freshStages = (mode: Mode): Stage[] => {
  const [core, app, wire] = STAGES;
  return (mode === "uninstall" ? [app, core, wire] : [core, app, wire]).map((s) => ({ ...s, status: "pending" }));
};

/** The steps named beside each screen. Welcome has none: it is the front door. */
export const STEPS: Record<Mode, readonly { label: string; screens: readonly Screen[] }[]> = {
  install: [
    { label: "License", screens: ["license"] },
    { label: "Folder", screens: ["location"] },
    { label: "Install", screens: ["progress", "failure"] },
    { label: "Done", screens: ["finish"] },
  ],
  uninstall: [
    { label: "Confirm", screens: ["confirm"] },
    { label: "Remove", screens: ["progress", "failure"] },
    { label: "Done", screens: ["removed"] },
  ],
};

export const isWindows = navigator.userAgent.includes("Windows");
/** Where settings, keys, chats and memories are, written so it can be pasted. */
export const DATA_DIR = isWindows ? "%USERPROFILE%\\.regent" : "~/.regent";
