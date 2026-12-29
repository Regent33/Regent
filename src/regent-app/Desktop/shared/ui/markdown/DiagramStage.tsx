'use client';
// A diagram you can move around in: drag, wheel, two fingers, the keys, and
// three buttons. Butler's stage and the full screen view of a chat use it.
import { type ReactNode, useEffect } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { MinusIcon, PlusIcon } from '@/shared/ui/icons';
import { useDiagramViewport } from '@/shared/ui/markdown/useDiagramViewport';

export function DiagramStage({ children, about, solid = false, className, onMoved }: {
  /** The drawing, told how much larger it is shown. */
  children: (zoom: number) => ReactNode;
  /** What is shown: the view begins anew with another one. */
  about: string;
  /** It zooms by itself (a body in space), so it is only moved here. */
  solid?: boolean;
  /** Where it stands: how far from the top and the bottom. */
  className: string;
  /** It stands somewhere else now. */
  onMoved?: () => void;
}) {
  const s = t().butler;
  const { viewportRef, view, resetView, zoomFromCenter, handlers } = useDiagramViewport();
  useEffect(resetView, [about, resetView]);
  useEffect(() => onMoved?.(), [view, onMoved]);
  return (
    <>
      <div
        ref={viewportRef}
        role="region"
        tabIndex={0}
        aria-label={s.diagramViewport}
        aria-describedby="diagram-help"
        className="absolute inset-0 touch-none overflow-hidden overscroll-none outline-none focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-accent [&:active]:cursor-grabbing [&:not(:active)]:cursor-grab"
        {...handlers}
      >
        <span id="diagram-help" className="sr-only">{s.diagramInteractionHelp}</span>
        <div className={`drawing-window absolute inset-x-0 ${className}`}>
          <div className="drawing-stage px-20" style={{ transform: `translate3d(${view.x}px, ${view.y}px, 0) scale(${solid ? 1 : view.k})` }}>
            {children(view.k)}
          </div>
        </div>
      </div>
      <div role="group" aria-label={s.diagramControls} className="glass-bar absolute! right-5 bottom-8 z-10 flex flex-col gap-0.5 rounded-2xl p-1.25">
        <Button variant="ghost" size="icon" aria-label={s.diagramZoomIn} onClick={() => zoomFromCenter(1.2)}>
          <PlusIcon />
        </Button>
        <Button variant="ghost" size="icon" aria-label={s.diagramResetView} title={s.diagramResetView} onClick={resetView} className="text-[11px] tabular-nums">
          {Math.round(view.k * 100)}%
        </Button>
        <Button variant="ghost" size="icon" aria-label={s.diagramZoomOut} onClick={() => zoomFromCenter(1 / 1.2)}>
          <MinusIcon />
        </Button>
      </div>
    </>
  );
}
