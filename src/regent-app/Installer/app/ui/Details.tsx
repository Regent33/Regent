// What Setup is doing, line by line. Closed, it shows the newest line, which is
// enough to see it is alive; opened, all of them.
import { useEffect, useRef, useState } from "react";
import { CARD } from "@/app/ui/Step";
import { ChevronRightIcon } from "@/shared/ui/iconsShell";

export function Details({
  log,
  open: held,
  onToggle,
}: {
  log: readonly string[];
  /** Left out, it opens and closes by itself. */
  open?: boolean;
  onToggle?: (open: boolean) => void;
}) {
  const [own, setOwn] = useState(false);
  const open = held ?? own;
  const box = useRef<HTMLDivElement>(null);
  // Keep the newest line in view as output streams in.
  useEffect(() => {
    if (box.current !== null) box.current.scrollTop = box.current.scrollHeight;
  }, [log, open]);
  useEffect(() => {
    box.current?.scrollIntoView({ block: "nearest" });
  }, [open]);

  return (
    <div className={`mt-auto flex flex-col pt-4 ${open ? "min-h-44 flex-1" : ""}`}>
      <div data-words className="flex w-max max-w-full items-center gap-3 text-xs text-text-tertiary">
        <button
          type="button"
          aria-expanded={open}
          onClick={() => (onToggle ?? setOwn)(!open)}
          className="flex shrink-0 cursor-pointer items-center gap-1 text-[13px] text-text-secondary hover:text-text-primary"
        >
          Details
          <ChevronRightIcon className={`size-3.5 transition-transform ${open ? "rotate-90" : ""}`} />
        </button>
        {!open && <span className="max-w-110 truncate">{log.at(-1)?.trim()}</span>}
      </div>
      {open && (
        <div
          ref={box}
          tabIndex={0}
          role="log"
          aria-live="off"
          aria-label="Details"
          className={`${CARD} mt-2.5 min-h-0 flex-1 overflow-y-auto p-3.5 font-mono text-xs leading-[1.6] break-words whitespace-pre-wrap text-text-secondary select-text`}
        >
          {log.length === 0 ? "Nothing was written down." : log.map((line, i) => <div key={i}>{line}</div>)}
        </div>
      )}
    </div>
  );
}
