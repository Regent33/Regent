// How large the page of the call is: the paper between the App's menu and its
// edges, not the window.
import { paper } from '@/shared/ui/dots/paper';

export interface StageSize {
  readonly width: number;
  readonly height: number;
}

export const stageSize = (): StageSize => ({
  width: paper.host?.clientWidth ?? window.innerWidth,
  height: paper.host?.clientHeight ?? window.innerHeight,
});

/** Tells `changed` when it grows or shrinks. Returns how to stop. */
export function onStageSize(changed: () => void): () => void {
  if (paper.host === undefined) return () => undefined;
  const sized = new ResizeObserver(changed);
  sized.observe(paper.host);
  return () => sized.disconnect();
}
