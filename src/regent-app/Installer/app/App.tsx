// The wizard: which screen is showing, and what moves it to the next. All state
// lives here; the screens only draw, and backend.ts talks to the Rust side.
import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { previewExisting, previewInstalled, previewMode, quit, run as runStages, startup, isTauri } from "@/app/backend";
import { freshStages, type InstallOptions, type Mode, type Screen, type Stage } from "@/app/state";
import { Confirm } from "@/app/screens/Confirm";
import { Failure } from "@/app/screens/Failure";
import { Finish } from "@/app/screens/Finish";
import { License } from "@/app/screens/License";
import { Location } from "@/app/screens/Location";
import { Progress } from "@/app/screens/Progress";
import { Removed } from "@/app/screens/Removed";
import { Welcome } from "@/app/screens/Welcome";
import { SLIDE_MS } from "@/app/ui/Poster";
import { Steps } from "@/app/ui/Step";
import { DotPaper } from "@/shared/ui/dots/DotPaper";
import { paper } from "@/shared/ui/dots/paper";

// Shown until the Rust side reports the real per-user path (the browser preview
// has none, so it keeps this).
const DEFAULT_DIR = "%LOCALAPPDATA%\\Programs\\Regent";
/** The steps, and the gap around the paper, in px (app/setup.css). */
const SIDE = 196;
const GAP = 8;

export function App() {
  const [mode, setMode] = useState<Mode>(previewMode);
  const [screen, setScreen] = useState<Screen>(previewMode === "uninstall" ? "confirm" : "welcome");
  const [options, setOptions] = useState<InstallOptions>({
    installDir: DEFAULT_DIR,
    addToPath: true,
    desktopShortcut: true,
  });
  const [stages, setStages] = useState<Stage[]>(() => freshStages(previewMode));
  const [log, setLog] = useState<string[]>([]);
  const [error, setError] = useState("");
  // A Regent already on this machine (macOS and Linux; Windows uses Apps &
  // features). The welcome screen offers to remove it instead.
  const [existing, setExisting] = useState(previewExisting);
  // Windows: the folder Regent is in so far. Into another one he moves.
  const [installedIn, setInstalledIn] = useState(previewInstalled);
  // Whether the BINARY was launched as an uninstaller (uninstall.exe), as
  // opposed to the user flipping into the uninstall flow from the welcome
  // screen. Decides what Cancel on the confirm screen means: quit the app
  // (there is nothing else an uninstaller could show) or back to welcome.
  const [nativeUninstall, setNativeUninstall] = useState(previewMode === "uninstall");

  useEffect(() => {
    if (!isTauri) return;
    startup()
      .then((s) => {
        setMode(s.mode);
        setStages(freshStages(s.mode));
        if (s.installDir) setOptions((o) => ({ ...o, installDir: s.installDir }));
        setExisting(s.existingInstall ?? null);
        setInstalledIn(s.installedIn);
        if (s.mode === "uninstall") {
          setNativeUninstall(true);
          setScreen("confirm");
        }
      })
      .catch(() => {});
  }, []);

  // "Remove it instead" on the welcome screen: flip the whole app into the
  // uninstall flow. From here on it is exactly the flow uninstall.exe runs.
  const uninstallInstead = () => {
    if (!existing) return;
    setMode("uninstall");
    setStages(freshStages("uninstall"));
    setOptions((o) => ({ ...o, installDir: existing }));
    setScreen("confirm");
  };
  const undoUninstall = () => {
    setMode("install");
    setStages(freshStages("install"));
    setScreen("welcome");
  };

  // Both flows report the same events and differ only in the command and the
  // screen they land on, so they share one runner.
  const run = useCallback(() => {
    setScreen("progress");
    setError("");
    setStages(freshStages(mode));
    setLog([]);
    void runStages(mode, options, (e) => {
      if (e.type === "stage") {
        setStages((all) => all.map((s) => (s.id === e.id ? { ...s, status: e.status } : s)));
      } else if (e.type === "log") {
        setLog((lines) => [...lines, e.line]);
      } else if (e.type === "failed") {
        setError(e.error);
        setScreen("failure");
      } else {
        setScreen(mode === "uninstall" ? "removed" : "finish");
      }
    });
  }, [mode, options]);

  const body = () => {
    switch (screen) {
      case "welcome":
        return (
          <Welcome onNext={() => setScreen("license")} existingInstall={existing} onUninstall={uninstallInstead} />
        );
      case "license":
        return <License onBack={() => setScreen("welcome")} onNext={() => setScreen("location")} />;
      case "location":
        return (
          <Location
            options={options}
            installedIn={installedIn}
            onChange={setOptions}
            onBack={() => setScreen("license")}
            onInstall={run}
          />
        );
      case "confirm":
        return (
          <Confirm
            installDir={options.installDir}
            onCancel={nativeUninstall ? () => void quit() : undoUninstall}
            onUninstall={run}
          />
        );
      case "progress":
        return <Progress mode={mode} stages={stages} log={log} />;
      case "finish":
        return <Finish options={options} />;
      case "removed":
        return <Removed onClose={() => void quit()} />;
      case "failure":
        return (
          <Failure
            mode={mode}
            stages={stages}
            options={options}
            error={error}
            log={log}
            onRetry={run}
            onBack={() => setScreen(mode === "uninstall" ? "confirm" : "location")}
          />
        );
    }
  };

  // The first and the last screen have the window to themselves; the steps in
  // between keep the list of steps beside them.
  const whole = screen === "welcome" || screen === "finish" || screen === "removed";
  const win = useRef<HTMLDivElement>(null);
  const was = useRef(whole);
  // The dots stand from the first frame as they will when the paper has slid.
  useLayoutEffect(() => {
    if (win.current === null || was.current === whole) return undefined;
    was.current = whole;
    paper.glide(win.current.clientWidth - GAP - (whole ? GAP : SIDE));
    const id = window.setTimeout(() => paper.glide(), SLIDE_MS);
    return () => {
      window.clearTimeout(id);
      paper.glide();
    };
  }, [whole]);
  return (
    <div ref={win} className="setup grid h-full" data-whole={whole || undefined}>
      <Steps mode={mode} screen={screen} />
      <DotPaper className="paper rounded-2xl">
        {/* key={screen} remounts, so the entrance plays for each screen. */}
        <main key={screen} className="absolute inset-0">
          {body()}
        </main>
      </DotPaper>
    </div>
  );
}
