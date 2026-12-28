'use client';
// A diagram on Butler's stage: on the call's own paper, under its name, as large
// as fits over what is said. It grows while Regent writes it, and the piece he
// talks about stands out. The voice waits for its first picture; a diagram that
// can't be drawn lets go of the voice at once.
import { Suspense, useCallback, useEffect, useRef } from 'react';
import { inSpace } from '@/shared/diagram/inSpace';
import type { PresentSpec } from '@/shared/diagram/presentSpec';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { paper } from '@/shared/ui/dots/paper';
import { CloseIcon } from '@/shared/ui/icons';
import { DiagramStage } from '@/shared/ui/markdown/DiagramStage';
import { Drawing } from '@/shared/ui/markdown/SpecDiagram';

/** How long the diagram stands still before the paper makes room for it anew, in ms. */
const SETTLED = 160;

export function DiagramBackdrop({
  spec,
  said,
  onDismiss,
  onFail,
  onReady,
}: {
  spec: PresentSpec;
  /** What Regent has said of this answer so far. */
  said: string;
  onDismiss: () => void;
  onFail?: () => void;
  onReady: () => void;
}) {
  const s = t().butler;
  const late = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const settle = useCallback(() => {
    clearTimeout(late.current);
    late.current = setTimeout(() => paper.fit(), SETTLED);
  }, []);
  useEffect(() => {
    settle();
    return () => clearTimeout(late.current);
  }, [spec, settle]);
  const ready = useCallback(() => { settle(); onReady(); }, [settle, onReady]);
  const fail = useCallback(() => { onReady(); onFail?.(); }, [onReady, onFail]);
  return (
    <div className="absolute inset-0 overflow-hidden">
      <DiagramStage about={`${spec.type}|${spec.title}`} solid={inSpace(spec)} className="top-32 bottom-50" onMoved={settle}>
        {(zoom) => (
          <Suspense fallback={null}>
            <Drawing spec={spec} room={1100} said={said} zoom={zoom} onReady={ready} onFail={fail} />
          </Suspense>
        )}
      </DiagramStage>
      <div className="absolute top-13 left-1/2 z-10 -translate-x-1/2">
        <Button variant="secondary" size="sm" aria-label={s.diagramDismiss} onClick={onDismiss}>
          <CloseIcon className="size-3.5" />
          {s.diagramDismiss}
        </Button>
      </div>
      <h2 className="pointer-events-none absolute top-24 left-1/2 z-10 w-full max-w-[80%] -translate-x-1/2 text-center text-[22px] font-[640] tracking-[-0.015em] text-balance text-text-primary">
        {spec.title}
      </h2>
    </div>
  );
}
