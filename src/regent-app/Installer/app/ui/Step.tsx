// The frame every step between the first and the last page shares: what it is,
// what it needs, and its buttons along the bottom. The list of steps stands
// beside it, on the window, as the App keeps its own menu.
import { useEffect, useRef, type ReactNode } from "react";
import { version } from "@/package.json";
import { STEPS, type Mode, type Screen } from "@/app/state";
import { usePaper } from "@/shared/ui/dots/paper";
import { CheckIcon, CloseIcon } from "@/shared/ui/icons";
import { GlassShades } from "@/shared/ui/shades/GlassShades";

/** A sheet on the paper, for what you read or fill in. */
export const CARD = "rounded-xl bg-paper shadow-[inset_0_0_0_1px_var(--stroke-tertiary)]";

export function Steps({ mode, screen }: { mode: Mode; screen: Screen }) {
  const steps = STEPS[mode];
  const now = steps.findIndex((s) => s.screens.includes(screen));
  const mark = "ml-auto size-3.75";
  return (
    <aside className="steps flex flex-col px-2.5 pt-1 pb-1.5">
      <p className="flex h-9 items-center gap-2.5 px-1.5 text-[13.5px] font-[640]">
        <span aria-hidden className="regent-picture grid size-7.5 place-items-center rounded-lg">
          <GlassShades px={1} sweep="none" float={false} />
        </span>
        {mode === "uninstall" ? "Remove Regent" : "Regent Setup"}
      </p>
      <ol aria-label="Setup steps" className="mt-3.5 grid gap-0.5">
        {steps.map(({ label }, i) => (
          <li
            key={label}
            aria-current={i === now ? "step" : undefined}
            className={`flex h-8.5 items-center rounded-md px-3 text-[13.5px] transition-colors duration-200 ${
              i === now
                ? "bg-sel font-[560] text-text-primary shadow-[inset_0_1px_0_var(--edge)]"
                : i < now
                  ? "text-text-secondary"
                  : "text-text-tertiary"
            }`}
          >
            {label}
            {i < now && <CheckIcon className={`${mark} text-accent`} />}
            {i < now && <span className="sr-only">, done</span>}
            {i === now && screen === "failure" && <CloseIcon className={`${mark} text-danger`} />}
          </li>
        ))}
      </ol>
      <p className="mt-auto px-3 text-xs text-text-tertiary">Version {version}</p>
    </aside>
  );
}

/** A page's heading. Focus moves to it when the page opens, because the button
 *  that opened it is gone: keys and a screen reader start here. */
export function Title({ children, className }: { children: ReactNode; className: string }) {
  const el = useRef<HTMLHeadingElement>(null);
  useEffect(() => {
    el.current?.focus({ preventScroll: true });
  }, []);
  return (
    <h1 ref={el} tabIndex={-1} data-words className={`w-max max-w-full outline-none! ${className}`}>
      {children}
    </h1>
  );
}

export function Step({
  title,
  lead,
  children,
  footer,
}: {
  title: string;
  lead: ReactNode;
  children: ReactNode;
  /** Buttons: the way back first, the way on last. */
  footer?: ReactNode;
}) {
  usePaper("paper");
  return (
    <section className="pop-page flex h-full flex-col px-9 pt-8 pb-7">
      <Title className="text-[28px] leading-tight font-[650] tracking-[-0.028em]">{title}</Title>
      <p data-words className="mt-1.5 max-w-120 text-[13.5px] leading-[1.5] text-pretty text-text-secondary">
        {lead}
      </p>
      {/* The margin gives focus rings room inside the scrolling box. */}
      <div className="-mx-1 mt-4 flex min-h-0 flex-1 flex-col overflow-y-auto p-1">{children}</div>
      {footer !== undefined && <footer className="mt-5 flex items-center gap-2 [&>:first-child]:mr-auto">{footer}</footer>}
    </section>
  );
}

/** A folder as text to copy. It may break after a slash, never inside a name. */
export function Folder({ dir }: { dir: string }) {
  return (
    <span className="break-words select-text">
      {dir.split(/(?<=[\\/])/).map((part, i) => (
        <span key={i}>
          {part}
          <wbr />
        </span>
      ))}
    </span>
  );
}
