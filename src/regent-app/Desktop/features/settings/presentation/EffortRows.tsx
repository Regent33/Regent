'use client';
// Settings → Model: how hard the model thinks, whether it may, how fast it
// answers, and how many
// agents share a request. The same settings as the card over the message box,
// with the same words.
import { t } from '@/shared/i18n/t';
import { Switch } from '@/shared/ui/Switch';
import { asEffort, efforts } from '@/shared/ui/effort/effortStore';
import { fastStore, store, swarmStore, thinkingStore } from '@/shared/ui/effort/settings';
import { AgentsStepper } from '@/shared/ui/effort/AgentsStepper';
import { useEffort, useFastWords, useSwarm, useThinkingWords } from '@/shared/ui/effort/useEffort';
import { FieldRow, SelectField } from '@/features/settings/presentation/primitives';

export function EffortRows() {
  const s = t().effort;
  const { value, error } = useEffort();
  const thinking = useThinkingWords();
  const fast = useFastWords();
  const swarm = useSwarm();
  const problem = error ?? thinking.error ?? fast.error ?? swarm.error;
  return (
    <div className="mt-3">
      <FieldRow
        label={s.label}
        description={thinking.on ? s.about[value] : s.thinking.waits}
        control={
          <SelectField
            label={s.label}
            value={value}
            options={efforts.map((level) => ({ value: level, label: s.names[level] }))}
            onChange={(next) => void store.select(asEffort(next))}
          />
        }
      />
      <FieldRow
        fit
        label={s.thinking.label}
        description={thinking.words}
        control={<Switch label={s.thinking.label} checked={thinking.on} onChange={(on) => void thinkingStore.select(on)} />}
      />
      <FieldRow
        fit
        label={s.fast.label}
        description={fast.words}
        control={<Switch label={s.fast.label} checked={fast.on} onChange={(on) => void fastStore.select(on)} />}
      />
      <FieldRow
        fit
        label={s.swarm.label}
        description={swarm.words}
        control={<Switch label={s.swarm.label} checked={swarm.on} onChange={(on) => void swarmStore.select(on)} />}
      />
      <FieldRow fit label={s.swarm.at} description={s.swarm.cost} control={<AgentsStepper />} />
      {problem !== undefined && <p role="alert" className="text-xs text-danger">{problem}</p>}
    </div>
  );
}
