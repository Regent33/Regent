'use client';
// The bar floating at the bottom of the stage. A motion gets play/pause (Space
// too, when the stage has focus), a scrub track, the time and a loop toggle; a
// mockup or prototype gets its screens as a segmented row instead. Then the
// size menu. Two clusters that sit on one line when the stage is wide and
// stack when it is narrow, so nothing is ever cut off.
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { PauseIcon, PlayIcon, RepeatIcon } from '@/shared/ui/icons';
import { Segmented } from '@/shared/ui/Segmented';
import { clockText } from '@/features/regent-create/domain/time';
import type { ProjectDetail } from '@/features/regent-create/domain/project';
import type { Preview } from '@/features/regent-create/viewmodels/usePreview';
import type { MenuId } from './ProjectHeader';
import { SizeMenu } from './SizeMenu';

/** A motion's bar: the frame's width (`--frame-w`, set by the stage), never
 * under 28rem, never wider than the stage. The loading skeleton uses it too. */
export const BAR_WIDTH = 'min(100%, max(28rem, var(--frame-w)))';

/** The scrub track is drawn (a rail, the played part, a knob) under a real
 * range input that is see-through: the input keeps the keyboard and pointer
 * behaviour, the focus ring is drawn on the wrapper. */
function Scrub({ preview: p }: { preview: Preview }) {
  const s = t().create;
  const played = Math.min(1, Math.max(0, p.ms / p.durationMs));
  return (
    <div className="relative h-7 min-w-40 flex-1 rounded-full has-focus-visible:outline-2 has-focus-visible:outline-offset-2 has-focus-visible:outline-accent">
      <div className="absolute inset-x-1.5 top-1/2 h-1 -translate-y-1/2 rounded-full bg-track" />
      <div className="absolute left-1.5 top-1/2 h-1 -translate-y-1/2 rounded-full bg-accent" style={{ width: `calc((100% - 12px) * ${played})` }} />
      <div
        className="absolute top-1/2 size-3.5 -translate-x-1/2 -translate-y-1/2 rounded-full border-2 border-surface-raised bg-accent"
        style={{ left: `calc(6px + (100% - 12px) * ${played})` }}
      />
      <input
        type="range"
        aria-label={s.scrub}
        aria-valuetext={`${clockText(p.ms)} / ${clockText(p.durationMs)}`}
        className="absolute inset-0 size-full cursor-pointer opacity-0"
        min={0}
        max={p.durationMs}
        step={10}
        value={Math.min(p.ms, p.durationMs)}
        onChange={(e) => p.scrub(Number(e.target.value))}
      />
    </div>
  );
}

export function Transport({
  detail,
  preview: p,
  openMenu,
  onSize,
}: {
  detail: ProjectDetail;
  preview: Preview;
  openMenu?: MenuId;
  onSize: (width: number, height: number) => void;
}) {
  const s = t().create;
  const timed = p.durationMs > 0;
  const hasScreens = !timed && p.screens.length > 0;
  return (
    // A note under the bar fits the stage's bottom room (pb-21), so the frame never moves.
    <div className="pointer-events-none absolute inset-x-4 bottom-4 z-10 flex flex-col items-center gap-1.5">
      <div
        role="group"
        aria-label={s.transport}
        className="glass-bar pointer-events-auto flex min-h-11 max-w-full flex-wrap items-center justify-center gap-x-3 gap-y-1.5 rounded-2xl p-1.75"
        // A motion's bar is as wide as its frame, and the scrub takes the room.
        // Screen tabs keep their own width.
        style={{ width: timed ? BAR_WIDTH : undefined }}
      >
        {timed && (
          <div className="flex min-w-0 flex-auto items-center gap-2">
            <Button
              size="iconSm"
              className="foam size-8"
              aria-label={p.playing ? s.pause : s.play}
              onClick={p.toggle}
            >
              {p.playing ? <PauseIcon /> : <PlayIcon />}
            </Button>
            <Scrub preview={p} />
            <span className="w-24 shrink-0 text-center text-xs tabular-nums text-text-secondary">
              {clockText(p.ms)} / {clockText(p.durationMs)}
            </span>
            <Button
              variant="ghost"
              size="iconSm"
              // On is a ring and a teal glyph, not a grey fill: that vanished on the dark bar.
              // A ring is a box-shadow, so it never fights the variant's own colours.
              className={p.loop ? 'ring-1 ring-inset ring-accent/60' : ''}
              aria-label={s.loop}
              aria-pressed={p.loop}
              title={s.loop}
              onClick={() => p.setLoop(!p.loop)}
            >
              <RepeatIcon className={p.loop ? 'size-4 text-accent' : 'size-4'} />
            </Button>
          </div>
        )}
        {hasScreens && (
          <Segmented
            label={s.screens}
            value={p.screen}
            onChange={p.showScreen}
            options={p.screens.map((name) => ({ id: name, label: name }))}
            className="max-w-[min(24rem,100%)]"
          />
        )}
        <div className={`flex items-center ${timed || hasScreens ? 'border-l border-stroke-primary pl-3' : ''}`}>
          <SizeMenu detail={detail} preview={p} defaultOpen={openMenu === 'size'} onSize={onSize} />
        </div>
      </div>
      {detail.offTimeline && <p className="on-paper m-0 text-center text-xs text-text-secondary">{detail.kind === 'prototype' ? s.unfinished : s.offTimeline}</p>}
    </div>
  );
}
