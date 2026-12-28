'use client';
// Effort on its own, where the model is not picked: Create's prompt box, and
// Chat's bar (`compact`) while a long message has pushed the model pill out.
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { Popover } from '@/shared/ui/Popover';
import { EffortCard } from './EffortCard';
import type { Effort } from './effortStore';
import { stepOf } from './levels';
import { useEffort, useThinking } from './useEffort';

function Bars({ level }: { level: Effort }) {
  const lit = level === 'default' ? 0 : stepOf(level);
  return (
    <svg aria-hidden width="14" height="14" viewBox="0 0 14 14" fill="currentColor">
      {[1, 2, 3, 4].map((n) => (
        <rect key={n} x={n * 3.5 - 3} y={13 - n * 3} width="2.5" height={n * 3} rx="1" opacity={n <= lit ? 1 : 0.4} />
      ))}
    </svg>
  );
}

export function EffortPill({ compact = false }: { compact?: boolean }) {
  const s = t().effort;
  const { value: level, error } = useEffort();
  const value = useThinking().value ? level : 'default'; // it waits while Thinking is off
  const now = s.now(s.names[value]);
  return (
    <Popover
      label={s.label}
      side="up"
      onBar
      width="w-80"
      trigger={(trigger) => (
        <Button
          variant="ghost"
          size={compact ? 'icon' : 'sm'}
          className={`h-9 shrink-0 rounded-full ${compact ? 'w-9' : ''} ${error === undefined ? '' : 'text-danger'}`}
          aria-label={now}
          title={error ?? now}
          {...trigger}
        >
          <Bars level={value} />
          {!compact && (value === 'default' ? s.short : s.names[value])}
        </Button>
      )}
    >
      <EffortCard />
    </Popover>
  );
}
