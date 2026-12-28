// The first and the last page: a few words on the left, and Regent in dots
// beside them, as tall as the window.
import { useEffect, useState, type ReactNode } from "react";
import { paper, usePaper } from "@/shared/ui/dots/paper";

/** As long as the paper takes to slide over the steps (app/setup.css). */
export const SLIDE_MS = 440;
/** Less paper than this, and the steps are still beside it. */
const WHOLE = 800;
/** From the right edge to the middle of his face. */
const ASIDE = 256;

/** Regent in dots. He comes once the paper has slid open: half of him would be
 *  cut off on the way. */
export function useHim(lay: () => { middle?: number; faceTop?: number }) {
  const [here, setHere] = useState(paper.host === undefined || paper.host.clientWidth > WHOLE);
  useEffect(() => {
    if (here) return undefined;
    const id = window.setTimeout(() => setHere(true), SLIDE_MS);
    return () => window.clearTimeout(id);
  }, [here]);
  usePaper(here ? "face" : "paper", lay);
}

export function Poster({ children }: { children: ReactNode }) {
  useHim(() => ({ middle: (paper.host?.clientWidth ?? 0) - ASIDE }));
  return <section className="pop-page flex h-full w-95 flex-col items-start justify-center pl-11">{children}</section>;
}
