'use client';
// Thinking, Fast mode and the swarm in the effort card: a line each, so the
// open card needs no scrolling. What each means in a sentence is on hover, for
// screen readers, and in Settings; the line itself says only what is unexpected.
import { type ReactNode, useId } from 'react';
import { t } from '@/shared/i18n/t';
import { Switch } from '@/shared/ui/Switch';
import { fastStore, swarmStore, thinkingStore } from './settings';
import { AgentsStepper } from './AgentsStepper';
import { useFastWords, useSwarm, useThinkingWords } from './useEffort';

function Row({ label, on, words, note, error, onChange, children }: {
  label: string; on: boolean; words: string; note?: string; error?: string; onChange: (on: boolean) => void; children?: ReactNode;
}) {
  const about = useId();
  return (
    <div title={words}>
      <div className="flex h-9 items-center gap-3">
        <span className="shrink-0 text-[13px] font-[580] text-text-primary">{label}</span>
        <span aria-hidden className="min-w-0 flex-1 truncate text-right text-xs text-text-secondary">{note}</span>
        {children}
        <Switch label={label} describedBy={about} checked={on} onChange={onChange} />
      </div>
      <p id={about} role="status" className="sr-only">{words}</p>
      {error !== undefined && <p role="alert" className="pb-1.5 text-xs text-danger">{error}</p>}
    </div>
  );
}

export function MoreRows() {
  const s = t().effort;
  const thinking = useThinkingWords();
  const fast = useFastWords();
  const swarm = useSwarm();
  return (
    <div className="mt-1.5">
      <Row
        label={s.thinking.label}
        on={thinking.on}
        words={thinking.words}
        note={thinking.does && s.thinking.short[thinking.does]}
        error={thinking.error}
        onChange={(on) => void thinkingStore.select(on)}
      />
      <Row
        label={s.fast.label}
        on={fast.on}
        words={fast.words}
        note={fast.does && s.fast.short[fast.does]}
        error={fast.error}
        onChange={(on) => void fastStore.select(on)}
      />
      <Row label={s.swarm.label} on={swarm.on} words={swarm.words} error={swarm.error} onChange={(on) => void swarmStore.select(on)}>
        {swarm.shares && <AgentsStepper />}
      </Row>
    </div>
  );
}
