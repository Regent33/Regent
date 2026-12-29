import { useEffect, useRef, useState } from "react";
import type { Mode, Stage } from "@/app/state";
import { Details } from "@/app/ui/Details";
import { Press } from "@/app/ui/Press";
import { Step } from "@/app/ui/Step";
import { paper } from "@/shared/ui/dots/paper";
import { Wave } from "@/shared/ui/dots/Wave";
import { CheckIcon, CloseIcon } from "@/shared/ui/icons";

const STATUS = { pending: "Waiting", running: "Working", done: "Done", failed: "Failed" } as const;

export function Progress({ mode, stages, log }: { mode: Mode; stages: readonly Stage[]; log: readonly string[] }) {
  const removing = mode === "uninstall";
  const title = removing ? "Removing Regent" : "Installing Regent";
  // Opened details take the room of the word; the list still says it all.
  const [open, setOpen] = useState(false);
  return (
    <Step title={title} lead="This takes about a minute. Please keep this window open.">
      {!removing && !open && <Press label={title} stages={stages.map((s) => s.status)} />}
      <Stages stages={stages} hints={!removing} />
      <Details log={log} open={open} onToggle={setOpen} />
    </Step>
  );
}

/** What a screen reader needs to follow along; the details stream far too fast
 *  to announce. Rings run out over the paper from the stage being worked on. */
function Stages({ stages, hints }: { stages: readonly Stage[]; hints: boolean }) {
  const list = useRef<HTMLUListElement>(null);
  const at = stages.findIndex((s) => s.status === "running");
  useEffect(() => {
    const mark = list.current?.children[at]?.firstElementChild;
    if (mark === null || mark === undefined) return undefined;
    paper.dots?.work(0.8, paper.spot(mark));
    return () => paper.dots?.work(0);
  }, [at]);
  return (
    <ul ref={list} role="status" className="mt-6 grid shrink-0 gap-3.5">
      {stages.map(({ id, label, hint, status }) => (
        <li key={id} className="flex items-center gap-3.5">
          <span aria-hidden className="grid w-11 place-items-center">
            {status === "done" && (
              <span className="foam grid size-5.5 place-items-center rounded-sm motion-safe:animate-[fadeIn_200ms_var(--ease-pop)]">
                <CheckIcon className="size-3.5" />
              </span>
            )}
            {status === "failed" && <CloseIcon className="size-4.5 text-danger" />}
            {status === "running" && <Wave />}
          </span>
          <span data-words className={status === "pending" ? "text-text-tertiary" : ""}>
            <b className="block w-max text-[13.5px] font-[580]">{label}</b>
            {hints && <span className="block w-max text-[12.5px] text-text-secondary">{hint}</span>}
          </span>
          <span className="sr-only">{STATUS[status]}</span>
        </li>
      ))}
    </ul>
  );
}
