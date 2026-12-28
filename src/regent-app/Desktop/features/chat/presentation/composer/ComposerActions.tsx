import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ButlerIcon, MicIcon, SendIcon, StopIcon } from '@/shared/ui/icons';
import { useAutoMode } from '@/shared/state/autoMode';
import { toggleButler } from '@/shared/state/butler';
import { open as openOverlay } from '@/shared/state/overlays';
import type { useComposer } from '../../viewmodels/useComposer';
import { EffortPill } from '@/shared/ui/effort/EffortPill';
import { ModelPill } from './ModelPill';

/** What the effort button takes, with its gap, while the other controls are out. */
export const EFFORT_PX = 42;

export function ComposerActions({
  model,
  busy,
  onStop,
}: {
  model: ReturnType<typeof useComposer>;
  busy: boolean;
  onStop: () => void;
}) {
  const { s, collapsed, clusterWidth, clusterInnerRef, speech, micLabel, elapsed, value, files, submit } =
    model;
  const auto = useAutoMode();
  // Measured width and inverse translation keep controls stationary while fading.
  return (
    <>
      <div
        inert={collapsed}
        style={{ width: collapsed ? 0 : (clusterWidth ?? undefined) }}
        className={`shrink-0 ease-out motion-safe:transition-opacity motion-safe:duration-200 ${
          collapsed ? 'opacity-0' : 'opacity-100'
        }`}
      >
        <div
          ref={clusterInnerRef}
          style={{
            transform: collapsed && clusterWidth ? `translateX(${-clusterWidth}px)` : undefined,
          }}
          className="flex w-max items-center gap-0.75"
        >
          <Button
            variant="ghost"
            size="icon"
            aria-label={t().shell.titlebar.butler}
            title={t().shell.titlebar.butler}
            onClick={toggleButler}
          >
            <ButlerIcon />
          </Button>

          <Button
            variant={speech.state === 'recording' ? 'default' : 'ghost'}
            size="icon"
            aria-label={micLabel}
            title={micLabel}
            disabled={
              busy || speech.state === 'starting' || speech.state === 'transcribing' || !speech.supported
            }
            className={speech.state === 'recording' ? 'motion-safe:animate-pulse' : ''}
            onClick={speech.toggle}
          >
            <MicIcon />
          </Button>

          {auto && (
            <Button variant="ghost" size="sm" className="h-9" title={s.autoOn} aria-label={s.autoOn} onClick={() => openOverlay('settings', 'safety')}>
              {s.auto}
            </Button>
          )}
          <ModelPill locked={busy} />
        </div>
      </div>

      {/* A long message is when you want more effort: it stays in reach. */}
      {collapsed && <EffortPill compact />}

      {busy ? (
        <div className="flex shrink-0 items-center gap-1.5">
          {elapsed !== undefined && (
            <span className="tabular-nums text-xs text-text-tertiary">{elapsed}</span>
          )}
          <Button
            variant="default"
            size="icon"
            aria-label={s.stop}
            className="foam ml-1 size-9 shrink-0"
            onClick={onStop}
          >
            <StopIcon />
          </Button>
        </div>
      ) : (
        <Button
          variant="default"
          size="icon"
          aria-label={s.send}
          data-send
          className="foam ml-1 size-9 shrink-0 disabled:cursor-default! disabled:opacity-100!"
          disabled={model.pending || (value.trim() === '' && files.length === 0)}
          onClick={() => submit()}
        >
          <SendIcon />
        </Button>
      )}
    </>
  );
}
