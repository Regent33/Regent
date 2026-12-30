// REGENT as a progress bar, coming off the press: sparse dots, then dots that
// swell while a pair of letters is worked on, then solid print. It never
// guesses at a percentage, because Setup does not know one.
import type { StageStatus } from "@/app/state";

/** Two letters for each of the three stages. */
const PAIRS = ["RE", "GE", "NT"];

export function Press({ stages, label }: { stages: readonly StageStatus[]; label: string }) {
  return (
    <div
      data-words
      role="progressbar"
      aria-label={label}
      aria-valuemin={0}
      aria-valuemax={PAIRS.length}
      aria-valuenow={stages.filter((s) => s === "done").length}
      className="press mt-1 w-max shrink-0"
    >
      {PAIRS.map((pair, i) => (
        <span key={pair} aria-hidden data-state={stages[i]}>
          {pair}
        </span>
      ))}
    </div>
  );
}
