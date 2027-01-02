import { useState } from "react";
import type { InstallOptions, Mode, Stage } from "@/app/state";
import { Details } from "@/app/ui/Details";
import { CARD, Step } from "@/app/ui/Step";
import { Button } from "@/shared/ui/Button";
import { CloseIcon } from "@/shared/ui/icons";

/** What to try, by where it stopped (src-tauri/src/stages.rs). */
function advice(mode: Mode, stage: string | undefined, dir: string): string[] {
  const close = "Close Regent, and any terminal that is running it. A file in use cannot be replaced.";
  if (mode === "uninstall") return [close, "Then try again. If a file is still in use, restart the computer first."];
  if (stage === "wire")
    return ["Regent itself is in place. Only its shortcuts and settings are missing.", "Try again to finish them."];
  return [
    close,
    "Look whether your virus scanner has stopped something of Regent's. If so, allow it there.",
    `Check that Setup may write to ${dir}, or go back and pick another folder. Then try again.`,
  ];
}

export function Failure({
  mode,
  stages,
  options,
  error,
  log,
  onRetry,
  onBack,
}: {
  mode: Mode;
  stages: readonly Stage[];
  options: InstallOptions;
  error: string;
  log: readonly string[];
  onRetry: () => void;
  onBack: () => void;
}) {
  const [copied, setCopied] = useState(false);
  const failed = stages.find((s) => s.status === "failed");
  const title =
    mode === "uninstall"
      ? "Regent was not fully removed"
      : failed?.id === "wire"
        ? "Setup did not finish"
        : "Regent could not be installed";
  const copy = () =>
    void navigator.clipboard
      ?.writeText([error, ...log].join("\n"))
      .then(() => setCopied(true))
      .catch(() => {});

  return (
    <Step
      title={title}
      lead={failed ? `Setup stopped at: ${failed.label}.` : "Setup stopped before it could start."}
      footer={
        <>
          <Button data-words variant="ghost" onClick={onBack}>
            Back
          </Button>
          <Button data-words variant="secondary" onClick={copy}>
            <span aria-live="polite">{copied ? "Copied" : "Copy details"}</span>
          </Button>
          <Button onClick={onRetry}>Try again</Button>
        </>
      }
    >
      <div
        role="alert"
        className={`${CARD} flex max-h-32 shrink-0 gap-3 overflow-y-auto px-4.5 py-3.5 text-[13.5px] leading-[1.5]`}
      >
        <CloseIcon className="mt-0.5 size-4 shrink-0 text-danger" />
        <span className="min-w-0 break-words whitespace-pre-wrap select-text">{error || "It did not say why."}</span>
      </div>
      <h2 data-words className="mt-5 w-max text-[15px] font-[620]">
        What to do next
      </h2>
      <ol
        data-words
        className="mt-2 max-w-130 list-decimal space-y-1.5 pl-5 text-[13px] leading-[1.5] text-text-secondary marker:text-text-tertiary"
      >
        {advice(mode, failed?.id, options.installDir).map((line) => (
          <li key={line} className="break-words pl-1">
            {line}
          </li>
        ))}
      </ol>
      <p data-words className="mt-4 w-max text-xs text-text-tertiary">
        Still stuck? Copy the details and ask at{" "}
        <span className="select-text">github.com/Regent33/Regent/issues</span>
      </p>
      <Details log={log} />
    </Step>
  );
}
