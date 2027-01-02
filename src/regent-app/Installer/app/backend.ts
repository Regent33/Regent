// Every call Setup makes to its Rust side (src-tauri/src/lib.rs), in one place.
// Opened in a plain browser (`bun run dev`) there is no Rust side, so each call
// has a stand-in here and the whole wizard can still be walked:
//   /?uninstall  the removal flow
//   /?existing   Regent already installed (the welcome screen's offer)
//   /?installed=D:\\Regent   Windows: where Regent is so far (the folder page)
//   /?fail=app   a stage that goes wrong (core, app or wire)
import type { InstallOptions, Mode, StageStatus } from "@/app/state";

export const isTauri = "__TAURI_INTERNALS__" in window;
const preview = new URLSearchParams(window.location.search);

export const previewMode: Mode = preview.has("uninstall") ? "uninstall" : "install";
export const previewExisting = preview.has("existing") ? "~/.local/share/Regent" : null;
export const previewInstalled = preview.get("installed");

export interface Startup {
  mode: Mode;
  installDir: string;
  existingInstall: string | null;
  installedIn: string | null;
}

export type InstallEvent =
  | { type: "stage"; id: string; status: StageStatus }
  | { type: "log"; line: string }
  | { type: "done" }
  | { type: "failed"; error: string };

/** What went wrong, as something to show. Rust sends plain strings. */
export const reason = (e: unknown): string => (e instanceof Error ? e.message : String(e));

async function invoke<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  const core = await import("@tauri-apps/api/core");
  return core.invoke<T>(command, args);
}

/** Which flow this is, and where. The Rust side tells them apart by the name of
 *  its own exe, so this is the first thing to ask. */
export const startup = (): Promise<Startup> => invoke<Startup>("startup");

/** Rejects with a sentence that says why the folder cannot be used. */
export async function checkLocation(dir: string): Promise<void> {
  if (isTauri) await invoke("check_location", { dir });
}

/** The folder picked in the system's own dialog, or null. */
export async function pickFolder(defaultPath: string): Promise<string | null> {
  if (!isTauri) return null;
  const { open } = await import("@tauri-apps/plugin-dialog");
  const picked = await open({ directory: true, defaultPath });
  return typeof picked === "string" ? picked : null;
}

/** Starts the installed app and closes Setup. Rejects if the app cannot start. */
export async function launchApp(installDir: string): Promise<void> {
  if (isTauri) await invoke("launch_app", { installDir });
}

export async function quit(): Promise<void> {
  if (isTauri) await invoke("quit").catch(() => {});
}

/** Installs or removes, reporting each step; ends in one `done` or `failed`. */
export async function run(
  mode: Mode,
  options: InstallOptions,
  on: (event: InstallEvent) => void,
): Promise<void> {
  if (!isTauri) return simulate(mode, on);
  // Listen first, then start: the first stage reports at once.
  const { listen } = await import("@tauri-apps/api/event");
  const unlisten = await listen<InstallEvent>("install-event", ({ payload }) => {
    if (payload.type === "done" || payload.type === "failed") unlisten();
    on(payload);
  });
  try {
    if (mode === "uninstall") await invoke("start_uninstall", {});
    else await invoke("start_install", { options });
  } catch (e) {
    unlisten();
    on({ type: "failed", error: reason(e) });
  }
}

/** The stages in the order the Rust side runs them, with nothing behind them. */
async function simulate(mode: Mode, on: (event: InstallEvent) => void): Promise<void> {
  const wait = () => new Promise((done) => setTimeout(done, 700));
  for (const id of mode === "uninstall" ? ["app", "core", "wire"] : ["core", "app", "wire"]) {
    on({ type: "stage", id, status: "running" });
    on({ type: "log", line: `[preview] ${id}: working` });
    await wait();
    if (preview.get("fail") === id) {
      on({ type: "stage", id, status: "failed" });
      return on({ type: "failed", error: "Preview: this step was asked to fail." });
    }
    on({ type: "stage", id, status: "done" });
  }
  on({ type: "done" });
}
