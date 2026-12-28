'use client';
// The stage before there is anything to show: the frame's checkerboard,
// pulsing (still under reduced motion), and the transport bar's outline. Both
// are sized the way the real ones will be (the same measured box and fit, and
// the project's size when the list already knew it), so nothing jumps when the
// project arrives. A creation being made says so inside the frame; one that is
// only opening just announces it to a screen reader. When the turn ended with
// nothing made (an error, or only words), it stands still and says that.
import type { CSSProperties } from 'react';
import { t } from '@/shared/i18n/t';
import { useFitBox } from '@/features/regent-create/viewmodels/useFitBox';
import { checker } from './checker';
import { BAR_WIDTH } from './Transport';

export interface FrameSize {
  readonly width: number;
  readonly height: number;
}

/** A creation whose size nobody knows yet is drawn at 16:9, the usual video shape. */
const UNKNOWN: FrameSize = { width: 1920, height: 1080 };

export function StageSkeleton({ state, size = UNKNOWN }: { state: 'opening' | 'making' | 'nothing'; size?: FrameSize }) {
  const s = t().create;
  const waiting = state !== 'nothing';
  const { box, scaleFor } = useFitBox();
  const scale = scaleFor(size.width, size.height);
  const [width, height] = [size.width * scale, size.height * scale];
  return (
    <section
      aria-label={s.preview}
      className="relative flex min-h-0 min-w-0 flex-1 flex-col"
      style={{ '--frame-w': `${width}px` } as CSSProperties}
    >
      <div ref={box} className="flex min-h-0 flex-1 items-center justify-center overflow-hidden px-6 pb-21 pt-6">
        <div className="relative shrink-0 overflow-hidden rounded-lg bg-paper" style={{ width, height, boxShadow: 'var(--shadow-elev)' }}>
          <div aria-hidden className={`absolute inset-0 ${waiting ? 'motion-safe:animate-pulse' : ''}`} style={checker(8)} />
          {state !== 'opening' ? (
            <div role="status" className="relative flex size-full flex-col items-center justify-center gap-1 p-4 text-center">
              <p className="text-sm font-medium text-text-primary">{waiting ? s.makingTitle : s.nothingTitle}</p>
              <p className="text-balance text-xs text-text-secondary">{waiting ? s.makingHint : s.nothingHint}</p>
            </div>
          ) : (
            <span role="status" className="sr-only">
              {s.opening}
            </span>
          )}
        </div>
      </div>
      {waiting && (
        <div aria-hidden className="pointer-events-none absolute inset-x-4 bottom-4 flex justify-center">
          <div className="glass-bar h-11 max-w-full rounded-2xl" style={{ width: BAR_WIDTH }} />
        </div>
      )}
    </section>
  );
}
