'use client';
// The preview's size: a button that says the size it shows, a menu of presets
// (not a native select), W x H fields beside it for Custom, and a "Use this
// size" pill when the preview is not the project's own size.
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { CheckIcon, ChevronDownIcon } from '@/shared/ui/icons';
import { ListRow } from '@/shared/ui/ListRow';
import { Popover } from '@/shared/ui/Popover';
import { SIZE_PRESETS, type ProjectDetail, type SizePresetId } from '@/features/regent-create/domain/project';
import type { Preview } from '@/features/regent-create/viewmodels/usePreview';

const IDS: readonly SizePresetId[] = [...SIZE_PRESETS.map((x) => x.id), 'custom'];

const field =
  'h-7 w-16 rounded-sm bg-well px-2 text-center text-xs tabular-nums text-text-primary [appearance:textfield] [&::-webkit-inner-spin-button]:appearance-none';

export function SizeMenu({
  detail,
  preview: p,
  defaultOpen,
  onSize,
}: {
  detail: ProjectDetail;
  preview: Preview;
  defaultOpen?: boolean;
  onSize: (width: number, height: number) => void;
}) {
  const s = t().create;
  const name: Record<SizePresetId, string> = {
    own: s.sizeOwn, '1080p': s.size1080, '4k': s.size4k, vertical: s.sizeVertical, square: s.sizeSquare, custom: s.sizeCustom,
  };
  const dims = (id: SizePresetId): string | undefined => {
    if (id === 'custom') return undefined;
    const preset = SIZE_PRESETS.find((x) => x.id === id);
    return id === 'own' || preset === undefined ? `${detail.width}×${detail.height}` : `${preset.width}×${preset.height}`;
  };
  const differs = p.size.width !== detail.width || p.size.height !== detail.height;
  return (
    <div className="flex items-center gap-2">
      <Popover
        label={s.size}
        side="up"
        // The size sits at the bar's right end, so the menu opens leftward into the stage.
        align="right"
        width="w-56"
        defaultOpen={defaultOpen}
        trigger={(trigger) => (
          <Button variant="ghost" size="sm" className="tabular-nums" aria-label={`${s.size}: ${p.size.width}×${p.size.height}`} {...trigger}>
            {p.size.width}×{p.size.height}
            <ChevronDownIcon className="size-3" />
          </Button>
        )}
      >
        {(close) => (
          // Plain buttons, the current one pressed: Tab and Enter, no arrow-key menu to pretend to.
          <div className="flex flex-col p-1">
            {IDS.map((id) => (
              <ListRow
                key={id}
                aria-pressed={p.preset === id}
                label={name[id]}
                description={dims(id)}
                active={p.preset === id}
                trailing={p.preset === id ? <CheckIcon className="size-3.5 text-accent" /> : undefined}
                onClick={() => {
                  p.setPreset(id);
                  close();
                }}
              />
            ))}
          </div>
        )}
      </Popover>
      {p.preset === 'custom' && (
        <div className="flex items-center gap-1 text-xs text-text-tertiary">
          <input
            type="number"
            aria-label={s.width}
            className={field}
            value={p.custom.width}
            min={16}
            max={3840}
            step={2}
            onChange={(e) => p.setCustom(Number(e.target.value), p.custom.height)}
          />
          ×
          <input
            type="number"
            aria-label={s.height}
            className={field}
            value={p.custom.height}
            min={16}
            max={3840}
            step={2}
            onChange={(e) => p.setCustom(p.custom.width, Number(e.target.value))}
          />
        </div>
      )}
      {differs && (
        <Button
          variant="secondary"
          size="sm"
          title={s.useSize(p.size.width, p.size.height)}
          onClick={() => onSize(p.size.width, p.size.height)}
        >
          {s.useThisSize}
        </Button>
      )}
    </div>
  );
}
