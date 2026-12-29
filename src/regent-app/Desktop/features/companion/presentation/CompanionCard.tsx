'use client';
// Regent anywhere's widget: the diagram Regent drew for its answer, beside what
// you asked about. A dark HUD over other apps' pixels, so the drawing's theme
// tokens are re-pointed at a light-on-dark palette here. Solid, not frosted: a
// webview can't blur another app's pixels, so a see-through card let the page's
// own lines show through the drawing.
import { type CSSProperties, Suspense, useCallback, useState } from 'react';
import { GLASS_SOLID } from '@/features/companion/presentation/PillParts';
import type { PresentSpec } from '@/shared/diagram/presentSpec';
import { Drawing } from '@/shared/ui/markdown/SpecDiagram';

const HUD_TOKENS = {
  '--text-primary': 'hsl(36deg 18% 92%)',
  '--text-secondary': 'hsl(36deg 12% 80%)',
  '--text-tertiary': 'hsl(36deg 8% 64%)',
  '--accent': '#1fb3ac',
  '--accent-hover': '#1fb3ac',
  '--paper': 'rgb(30 30 33)', // GLASS_SOLID's fill: the words sit on it
} as CSSProperties;
/** Kept small, so a card covers little of what you are looking at. */
export const CARD_WIDTH = 440;
/** The tallest a picture's card gets. */
export const CARD_HEIGHT = 470;
/** Most diagrams need this much for words that can be read. */
const WIDE = 560;
/** A figure is drawn for a 760-wide stage, shown at CARD_WIDTH: its words stay ~15px. */
const FIGURE_LETTERS = 1.75;

export const cardWidth = (spec: PresentSpec): number => (spec.type === 'figure' ? CARD_WIDTH : WIDE);

export function CompanionCard({ spec }: { spec: PresentSpec }) {
  // A drawing that fails is no card; Regent still answers out loud.
  const [failed, setFailed] = useState<PresentSpec | undefined>(undefined);
  const fail = useCallback(() => setFailed(spec), [spec]);
  if (failed === spec) return null;
  return (
    <div
      className={`rounded-[22px] p-3 text-text-primary motion-safe:animate-[fadeIn_200ms_var(--ease-pop)] ${GLASS_SOLID}`}
      style={{ ...HUD_TOKENS, width: cardWidth(spec) }}
    >
      <p className="mb-2 px-1 text-[13px] font-semibold">{spec.title}</p>
      <div className="drawing-card">
        <Suspense fallback={<div className="drawing-wait" />}>
          <Drawing spec={spec} room={WIDE - 24} {...(spec.type === 'figure' ? { letters: FIGURE_LETTERS } : {})} onFail={fail} />
        </Suspense>
      </div>
    </div>
  );
}
