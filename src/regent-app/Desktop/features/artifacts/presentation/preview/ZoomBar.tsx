'use client';
// The bar that floats under a document: which page you are on, and how big.
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ChevronDownIcon, MinusIcon, PlusIcon } from '@/shared/ui/icons';
import type { Zoom } from '../../viewmodels/useZoom';

export interface PageSteps {
  readonly text: string;
  readonly back?: () => void;
  readonly next?: () => void;
}

export function ZoomBar({ zoom, pages }: { zoom: Zoom; pages?: PageSteps }) {
  const s = t().artifacts;
  const percent = `${Math.round(zoom.scale * 100)}%`;
  return (
    <div className="pointer-events-none absolute inset-x-0 bottom-3.5 z-10 flex justify-center">
      <div
        role="group"
        aria-label={s.tools}
        className="glass-bar pointer-events-auto flex items-center gap-0.5 rounded-xl p-1 text-xs text-text-secondary"
      >
        {pages !== undefined && (
          <>
            <Button
              variant="ghost"
              size="iconSm"
              aria-label={s.pageBack}
              title={s.pageBack}
              disabled={pages.back === undefined}
              onClick={pages.back}
            >
              <ChevronDownIcon className="size-4 rotate-180" />
            </Button>
            <span aria-live="polite" className="min-w-22 px-1 text-center tabular-nums">
              {pages.text}
            </span>
            <Button
              variant="ghost"
              size="iconSm"
              aria-label={s.pageNext}
              title={s.pageNext}
              disabled={pages.next === undefined}
              onClick={pages.next}
            >
              <ChevronDownIcon className="size-4" />
            </Button>
            <span aria-hidden className="mx-1 h-4 w-px bg-stroke-secondary" />
          </>
        )}
        <Button variant="ghost" size="iconSm" aria-label={s.zoomOut} title={s.zoomOut} disabled={zoom.out === undefined} onClick={zoom.out}>
          <MinusIcon className="size-4" />
        </Button>
        <Button
          variant="ghost"
          size="sm"
          className="min-w-13 px-1! tabular-nums"
          title={s.zoomFit}
          aria-label={`${percent}. ${s.zoomFit}`}
          onClick={zoom.fit}
        >
          {percent}
        </Button>
        <Button variant="ghost" size="iconSm" aria-label={s.zoomIn} title={s.zoomIn} disabled={zoom.in === undefined} onClick={zoom.in}>
          <PlusIcon className="size-4" />
        </Button>
      </div>
    </div>
  );
}
