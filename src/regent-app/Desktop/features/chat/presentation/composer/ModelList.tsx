'use client';
// The models to choose from, with a search field: the model pill's second face.
import { useEffect, useState } from 'react';
import { deaconRead } from '@/shared/infrastructure/rpc/client';
import { t } from '@/shared/i18n/t';
import { priceOfId, usePrices } from '@/shared/state/modelPrices';
import { menuLabels } from '@/features/chat/domain/modelLabels';
import { Button } from '@/shared/ui/Button';
import { ArrowLeftIcon } from '@/shared/ui/icons';
import { ListRow } from '@/shared/ui/ListRow';
import { NeedsModel } from '@/shared/ui/NeedsModel';

interface ModelRow {
  readonly id: string;
  readonly display_name: string;
  readonly current: boolean;
}

export function ModelList({ onPick, onBack }: { onPick: (id: string) => void; onBack: () => void }) {
  const s = t().chat.composer;
  const [models, setModels] = useState<readonly ModelRow[]>();
  const [query, setQuery] = useState('');
  const prices = usePrices();

  useEffect(
    () =>
      deaconRead<ModelRow[]>('model.list', {}, (r) => {
        if (r.ok && Array.isArray(r.value)) setModels(r.value);
      }),
    [],
  );

  const wanted = query.trim().toLocaleLowerCase();
  const visible = (models ?? []).filter((m) => `${m.id} ${m.display_name} ${menuLabels(m.id).label}`.toLocaleLowerCase().includes(wanted));
  return (
    <>
      <div className="flex items-center gap-1 border-b border-stroke-tertiary p-2">
        <Button variant="ghost" size="iconSm" aria-label={t().effort.back} title={t().effort.back} onClick={onBack}>
          <ArrowLeftIcon />
        </Button>
        <input
          autoFocus
          aria-label={s.searchModels}
          value={query}
          placeholder={s.searchModels}
          className="w-full rounded-md bg-well px-2.5 py-1.5 text-[13.5px] text-text-primary outline-none placeholder:text-text-tertiary"
          onChange={(event) => setQuery(event.target.value)}
        />
      </div>
      <div aria-label={s.openModelPicker} role="group" className="max-h-80 overflow-y-auto overscroll-contain p-1">
        {visible.map((model) => {
          const labels = menuLabels(model.id);
          return (
            <ListRow
              key={model.id}
              dense
              label={labels.label}
              description={[labels.provider, priceOfId(prices, model.id)].filter(Boolean).join(' · ')}
              title={model.id}
              active={model.current}
              aria-pressed={model.current}
              onClick={() => onPick(model.id)}
            />
          );
        })}
        {models?.length === 0 ? (
          <NeedsModel className="px-2.5 py-4" />
        ) : (
          visible.length === 0 && (
            <p className="px-2.5 py-1.5 text-xs text-text-tertiary">{models === undefined ? '…' : s.noModels}</p>
          )
        )}
      </div>
    </>
  );
}
