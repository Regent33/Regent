'use client';
// The mark Regent draws on the owner's real screen: a circle, box or
// underline traced like a pen stroke once the arrow lands. Accent over a
// soft dark halo so it reads on any app's pixels; it simply appears under
// reduced motion.
import type { MarkKind, MarkSpot } from '@/features/pointer/domain/mark';
import { markPath } from '@/features/pointer/domain/mark';

const DRAW =
  '@media (prefers-reduced-motion: no-preference){.rgm path{stroke-dasharray:1;stroke-dashoffset:1;' +
  'animation:rgm-draw .65s cubic-bezier(.3,.7,.4,1) forwards}}@keyframes rgm-draw{to{stroke-dashoffset:0}}';

export function Mark({ kind, spot }: { kind: MarkKind; spot: MarkSpot }) {
  const { d } = markPath(kind, spot);
  // A trace sits on the line itself: broader, like a highlighter.
  const width = kind === 'trace' ? 6 : 4;
  return (
    <svg aria-hidden className="rgm pointer-events-none fixed inset-0 size-full overflow-visible text-accent">
      <style>{DRAW}</style>
      <path d={d} pathLength={1} fill="none" stroke="rgb(0 0 0 / 0.35)" strokeWidth={width + 4} strokeLinecap="round" strokeLinejoin="round" />
      <path d={d} pathLength={1} fill="none" stroke="currentColor" strokeWidth={width} strokeLinecap="round" strokeLinejoin="round" />
    </svg>
  );
}
