'use client';
// Who answers, and how hard it thinks: one quiet pill left of Send. It opens
// the effort card, where the model's name opens the list of models. Picking
// one fires `model.set` and shows the response's `note` as a transient hint.
import { useEffect, useState } from 'react';
import { deaconRead, deaconRequest } from '@/shared/infrastructure/rpc/client';
import { useFallbackModel } from '@/shared/state/deaconBus';
import { unchosen, useMainModel } from '@/shared/state/mainModel';
import { t } from '@/shared/i18n/t';
import { menuLabels, shortLabel } from '@/features/chat/domain/modelLabels';
import { displayModel } from '@/shared/ui/displayModel';
import { Button } from '@/shared/ui/Button';
import { EffortCard } from '@/shared/ui/effort/EffortCard';
import { useEffort, useThinking } from '@/shared/ui/effort/useEffort';
import { ChevronDownIcon } from '@/shared/ui/icons';
import { Popover } from '@/shared/ui/Popover';
import { ModelList } from './ModelList';

const HINT_MS = 3200;

/** The open card. It starts on effort each time: closing it unmounts it. */
function ModelCard({ name, id, locked, onPick }: {
  name: string;
  id: string;
  locked: boolean;
  onPick: (id: string) => void;
}) {
  const [listing, setListing] = useState(false);
  // Asked for as the card opens: the list is one click further.
  useEffect(() => deaconRead('model.list', {}, () => undefined), []);
  if (listing) return <ModelList onPick={onPick} onBack={() => setListing(false)} />;
  return (
    <EffortCard>
      <button
        type="button"
        disabled={locked}
        title={id}
        aria-label={`${t().effort.changeModel}: ${name}`}
        onClick={() => setListing(true)}
        className="-ml-1.5 mt-0.5 flex w-fit max-w-full cursor-pointer items-center gap-1 rounded-md px-1.5 py-1 text-sm text-text-secondary transition-colors hover:bg-hover hover:text-text-primary disabled:cursor-default disabled:opacity-50"
      >
        <span className="truncate">{name}</span>
        <ChevronDownIcon className="size-3 shrink-0 -rotate-90" />
      </button>
    </EffortCard>
  );
}

/** `locked` keeps the model as it is during a turn; effort can still change. */
export function ModelPill({ locked = false }: { locked?: boolean }) {
  const s = t().chat.composer;
  const words = t().effort;
  const main = useMainModel();
  const none = unchosen(main);
  // Runtime failover (primary erroring, chain answering elsewhere) — shown as
  // a warning on the pill without touching the user's selected model.
  const fallback = useFallbackModel();
  const { value: level, error } = useEffort();
  // The level waits while Thinking is off, so the pill doesn't claim it.
  const effort = useThinking().value ? level : 'default';
  const [hint, setHint] = useState<string | undefined>(undefined);

  useEffect(() => {
    if (hint === undefined) return;
    const id = setTimeout(() => setHint(undefined), HINT_MS);
    return () => clearTimeout(id);
  }, [hint]);

  const pick = (modelId: string) => {
    void deaconRequest<{ model?: string; note?: string }>('model.set', { model: modelId }).then((r) => {
      if (!r.ok) return;
      if (typeof r.value?.note === 'string') setHint(r.value.note);
    });
  };

  const id = fallback ?? (none ? '' : (main.model ?? ''));
  const nobody = none ? t().needsModel.choose : s.model;
  const name = id === '' ? nobody : shortLabel(id);
  const note = hint ?? error;
  return (
    <div className="min-w-0 shrink">
      <Popover
        label={words.label}
        side="up"
        onBar
        width="w-80"
        trigger={(trigger) => (
          <Button
            variant="ghost"
            size="sm"
            className="h-9"
            aria-label={words.withModel(name, words.names[effort])}
            title={fallback !== undefined ? `${s.fallbackActive} ${displayModel(fallback)}` : undefined}
            {...trigger}
          >
            {fallback !== undefined && <span aria-hidden className="size-1.5 shrink-0 rounded-full bg-amber-500" />}
            <span className={`max-w-32 truncate ${fallback !== undefined ? 'text-amber-500' : ''}`}>{name}</span>
            {effort !== 'default' && <span className="effort-word" data-level={effort}>{words.names[effort]}</span>}
            <ChevronDownIcon className="size-3 shrink-0" />
          </Button>
        )}
      >
        {(close) => (
          <ModelCard
            name={id === '' ? nobody : menuLabels(id).label}
            id={displayModel(id)}
            locked={locked}
            onPick={(next) => {
              close();
              pick(next);
            }}
          />
        )}
      </Popover>
      {note !== undefined && (
        <p
          role={hint === undefined ? 'alert' : 'status'}
          className={`pop-menu absolute bottom-full right-0 z-10 mb-2 w-max max-w-[16rem] origin-bottom-right truncate rounded-sm bg-hover px-2 py-1 text-[11px] ${
            hint === undefined ? 'text-danger' : 'text-text-secondary'
          }`}
        >
          {note}
        </p>
      )}
    </div>
  );
}
