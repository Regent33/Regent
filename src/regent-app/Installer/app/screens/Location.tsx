import { useState } from "react";
import { checkLocation, pickFolder, reason } from "@/app/backend";
import { isWindows, type InstallOptions } from "@/app/state";
import { CARD, Step } from "@/app/ui/Step";
import { Button } from "@/shared/ui/Button";
import { Switch } from "@/shared/ui/Switch";

// The picker returns the folder you chose: a home *for* Regent, not Regent's
// own folder. Appending the name keeps a pick of `D:\Apps` from scattering
// bin/ and app/ loose into it, and makes uninstall's remove-the-directory safe.
// Already-named folders are left alone so browsing twice can't stutter into
// `...\Regent\Regent`.
const withRegent = (dir: string) => {
  const sep = dir.includes("\\") ? "\\" : "/";
  const trimmed = dir.replace(/[\\/]+$/, "");
  const last = trimmed.split(/[\\/]/).pop() ?? "";
  return last.toLowerCase() === "regent" ? trimmed : `${trimmed}${sep}Regent`;
};

/** `D:\Regent` and `d:/regent/` are one folder. */
const plain = (dir: string) => dir.trim().replaceAll("/", "\\").replace(/\\+$/, "").toLowerCase();

export function Location({
  options,
  installedIn,
  onChange,
  onBack,
  onInstall,
}: {
  options: InstallOptions;
  installedIn: string | null;
  onChange: (o: InstallOptions) => void;
  onBack: () => void;
  onInstall: () => void;
}) {
  const [error, setError] = useState("");

  const set = <K extends keyof InstallOptions>(k: K, v: InstallOptions[K]) => {
    setError("");
    onChange({ ...options, [k]: v });
  };

  // Ask whether this folder is usable before leaving the screen. The field
  // takes any path, and Setup may be running without administrator rights, so
  // `D:\Program Files\...` would otherwise fail several stages later with a raw
  // PowerShell error, long after the only screen that can fix it is gone.
  const install = async () => {
    setError("");
    try {
      await checkLocation(options.installDir);
    } catch (e) {
      setError(reason(e));
      return;
    }
    onInstall();
  };

  const browse = async () => {
    const picked = await pickFolder(options.installDir).catch(() => null);
    if (picked !== null) set("installDir", withRegent(picked));
  };

  return (
    <Step
      title="Where should Regent go?"
      lead="This folder suits most people. Setup checks that it can write there before it installs anything."
      footer={
        <>
          <Button data-words variant="ghost" onClick={onBack}>
            Back
          </Button>
          <Button onClick={install} disabled={options.installDir.trim() === ""}>
            Install
          </Button>
        </>
      }
    >
      <div className={`${CARD} px-5 pt-4 pb-2.5`}>
        <label htmlFor="folder" className="text-[13.5px] font-[580]">
          Folder
        </label>
        <div className="mt-2 flex gap-2">
          <input
            id="folder"
            value={options.installDir}
            onChange={(e) => set("installDir", e.target.value)}
            spellCheck={false}
            aria-invalid={error !== ""}
            aria-describedby={error ? "folder-error" : undefined}
            className="h-9 min-w-0 flex-1 rounded-md bg-well px-3 text-[13px] shadow-[inset_0_0_0_1px_var(--stroke-secondary)] outline-none select-text focus:shadow-[inset_0_0_0_1px_var(--accent)] aria-invalid:shadow-[inset_0_0_0_1px_var(--danger)]"
          />
          <Button variant="secondary" onClick={browse}>
            Browse…
          </Button>
        </div>
        {installedIn !== null && !error && plain(installedIn) !== plain(options.installDir) && (
          <p role="status" className="mt-2 text-[13px] leading-relaxed text-text-secondary">
            Regent is in <span className="break-words select-text">{installedIn}</span> now. Setup moves him here.
          </p>
        )}
        {error && (
          <p id="folder-error" role="alert" className="mt-2 text-[13px] leading-relaxed text-danger select-text">
            {error}
          </p>
        )}
        <div role="group" aria-label="Options" className="mt-3.5">
          <Option
            label="Use the regent command anywhere"
            hint="Adds Regent to your PATH, so any terminal knows it."
            on={options.addToPath}
            onChange={(v) => set("addToPath", v)}
          />
          <Option
            label="Put a shortcut on the desktop"
            hint={isWindows ? "Regent is in the Start menu either way." : undefined}
            on={options.desktopShortcut}
            onChange={(v) => set("desktopShortcut", v)}
          />
        </div>
      </div>
    </Step>
  );
}

function Option({
  label,
  hint,
  on,
  onChange,
}: {
  label: string;
  hint?: string;
  on: boolean;
  onChange: (on: boolean) => void;
}) {
  return (
    <div className="flex items-center gap-5 py-2.75">
      <div className="min-w-0 flex-1">
        <p className="text-[13.5px] font-[580]">{label}</p>
        {hint !== undefined && <p className="text-[12.5px] text-text-secondary">{hint}</p>}
      </div>
      <Switch label={label} checked={on} onChange={onChange} />
    </div>
  );
}
