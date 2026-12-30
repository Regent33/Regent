'use client';
// The stage: the project in a sandboxed frame, centred in a 24px gutter on a
// checkerboard (so a see-through page reads as see-through), scaled to fit,
// with the transport floating under it. The frame's sandbox gives scripts (and a
// prototype its forms), so the project's page has an opaque origin: no Tauri IPC,
// no reach into the app, no navigation of it. A preview error is a banner laid
// over the top of the stage, so it never moves the frame.
import type { CSSProperties } from 'react';
import { t } from '@/shared/i18n/t';
import { previewSandbox, type FrameSource, fitPercent } from '@/features/regent-create/domain/preview';
import type { ProjectDetail } from '@/features/regent-create/domain/project';
import { usePreview } from '@/features/regent-create/viewmodels/usePreview';
import { useMotionSound } from '../viewmodels/useMotionSound';
import { useSoundtrack } from '@/features/regent-create/viewmodels/useSoundtrack';
import { Banner } from './Banner';
import { checker } from './checker';
import type { MenuId } from './ProjectHeader';
import { Transport } from './Transport';

export function Stage({
  detail,
  source,
  openMenu,
  onSize,
}: {
  detail: ProjectDetail;
  source: FrameSource;
  openMenu?: MenuId;
  onSize: (width: number, height: number) => void;
}) {
  const s = t().create;
  const p = usePreview(detail);
  // The soundtrack plays from the page's own folder (none for an inline fixture).
  const base = 'src' in source ? source.src.replace(/index\.html.*$/, '') : undefined;
  const soundProblem = useMotionSound(p);
  useSoundtrack(detail.audio, p.ms, p.playing, base);
  return (
    <section
      aria-label={s.preview}
      tabIndex={0}
      className="relative flex min-h-0 min-w-0 flex-1 flex-col -outline-offset-2"
      // The frame's drawn width, which a motion's transport bar matches.
      style={{ '--frame-w': `${p.size.width * p.scale}px` } as CSSProperties}
      onKeyDown={(e) => {
        // Space plays and pauses when the stage itself has focus (not a button on it).
        if (e.key !== ' ' || e.target !== e.currentTarget || p.durationMs <= 0) return;
        e.preventDefault();
        p.toggle();
      }}
    >
      {/* Plain text, not a pill: it reads the scale, it is not a control. */}
      <span className="on-paper pointer-events-none absolute right-4 top-2 z-10 text-xs tabular-nums text-text-tertiary">
        {s.fit(fitPercent(p.scale))}
      </span>
      {(p.problem ?? soundProblem) !== undefined && (
        <Banner className="absolute inset-x-4 top-12 z-10">
          {s.previewFailed} {p.problem ?? soundProblem}
        </Banner>
      )}
      {/* The box that is measured: its content box is the frame's room. The
          bottom is longer, which is where the transport floats. */}
      <div ref={p.box} className="flex min-h-0 flex-1 items-center justify-center overflow-hidden px-6 pb-21 pt-6">
        <div
          className="relative shrink-0 overflow-hidden rounded-lg bg-paper"
          style={{
            width: p.size.width * p.scale,
            height: p.size.height * p.scale,
            boxShadow: 'var(--shadow-elev)',
            ...checker(8),
          }}
        >
          {/* Keyed on the version and the replays, so a new version or a seek
              back in time loads a fresh page and clock. */}
          <iframe
            key={p.frameKey}
            ref={p.frame}
            title={detail.title}
            {...source}
            sandbox={previewSandbox(detail.kind)}
            className="absolute left-0 top-0 border-0"
            style={{
              width: p.size.width,
              height: p.size.height,
              transform: `scale(${p.scale})`,
              transformOrigin: 'top left',
            }}
          />
        </div>
      </div>
      <Transport detail={detail} preview={p} openMenu={openMenu} onSize={onSize} />
    </section>
  );
}
