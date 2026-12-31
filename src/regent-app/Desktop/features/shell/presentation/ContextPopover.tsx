'use client';
// "Context 61%" in the bottom bar, and the window above it: how full this chat is, with
// what, and Compact (owner, 2026-12-31). The terminal's `/context` shows the same parts
// (shared/contracts/contextShare).
import { useState } from 'react';
import { colorOf, ContextSections } from '@/features/shell/presentation/ContextSections';
import { StatusBarPopover } from '@/features/shell/presentation/StatusBarPopover';
import { useContextBudget } from '@/features/shell/viewmodels/useContextBudget';
import { t } from '@/shared/i18n/t';
import { deaconRequest } from '@/shared/infrastructure/rpc/client';
import { useActiveSession } from '@/shared/state/activeSession';
import { useContextSnapshot } from '@/shared/state/deaconBus';
import { Button } from '@/shared/ui/Button';
import { modelName } from '@/shared/ui/displayModel';
import { CloseIcon } from '@/shared/ui/icons';
import { type Budget, contextParts, soonShorter } from '../../../../../shared/contracts/contextShare';

const SHEET = 'w-93 max-w-[calc(100vw-2rem)] max-h-[70vh] overflow-y-auto';

export function ContextPopover({ model }: { readonly model?: string }) {
  const s = t().shell.status;
  const session = useActiveSession();
  const budget = useContextBudget(session);
  const context = useContextSnapshot(session);
  const [open, setOpen] = useState(false);
  const close = () => setOpen(false);
  // While an answer runs the engine only knows the instructions: the last count stands in.
  const known: Budget = { compact_at: context?.compactAtTokens, ...budget, used: budget?.used ?? context?.contextTokens, max: budget?.max ?? context?.maxContextTokens };
  const [used, room] = [known.used ?? 0, known.max ?? 0];
  const soon = soonShorter(known);
  const fill = room === 0 ? undefined : `${Math.round((used / room) * 100)}%`;
  return (
    <StatusBarPopover
      open={open}
      onToggle={() => setOpen((o) => !o)}
      onClose={close}
      label={t().commands.use.title}
      align="right"
      widthClassName={SHEET}
      triggerContent={
        // Colour is a hint, never the only signal: the title says it too.
        <span className={soon ? 'text-amber-500' : undefined} title={soon ? s.contextCompactSoon : s.contextPanelLabel}>
          {s.context} {fill ?? s.placeholder}
        </span>
      }
    >
      <ContextWindow key={session} session={session} model={model} budget={budget} known={known} fill={fill} onClose={close} />
    </StatusBarPopover>
  );
}

interface WindowProps {
  readonly session?: string;
  readonly model?: string;
  readonly budget?: Budget;
  readonly known: Budget;
  readonly fill?: string;
  readonly onClose: () => void;
}

function ContextWindow({ session, model, budget, known, fill, onClose }: WindowProps) {
  const w = t().commands.use;
  const [state, setState] = useState<'compacting' | { readonly said: string }>();
  const [pointed, setPointed] = useState<string>();

  const shorten = async () => {
    setState('compacting');
    const done = await deaconRequest<{ compacted?: boolean }>('session.compact', { session_id: session });
    // Then it goes on under another number, and this window with it (useGoesOn).
    if (done.ok && done.value?.compacted === true) return setState(undefined);
    setState({ said: done.ok ? w.nothingOlder : done.error.message });
  };

  const parts = budget?.used === undefined ? [] : contextParts(known);
  return (
    <>
      <div className="flex items-center justify-between">
        <h2 className="text-[15px] font-semibold text-text-primary">{w.title}</h2>
        <button type="button" aria-label={w.close} onClick={onClose}
          className="-mr-1 flex size-6.5 cursor-pointer items-center justify-center rounded-md text-text-tertiary hover:bg-hover hover:text-text-primary">
          <CloseIcon className="size-3.5" />
        </button>
      </div>
      {fill === undefined ? (
        // Nothing is said until the engine answered.
        (budget !== undefined || session === undefined) && (
          <p className="mt-2 text-xs text-pretty text-text-secondary">{t().shell.status.contextPanelEmpty}</p>
        )
      ) : (
        <>
          <div className="mt-2 flex items-end justify-between gap-3">
            <div className="min-w-0">
              {model !== undefined && <p className="truncate text-xs text-text-tertiary">{modelName(model)}</p>}
              <p className="text-sm font-semibold text-text-primary">
                {w.tokensOf((known.used ?? 0).toLocaleString(), (known.max ?? 0).toLocaleString())} ({fill})
              </p>
            </div>
            <Button size="sm" variant="secondary" disabled={state === 'compacting' || budget?.used === undefined} onClick={() => void shorten()}>
              {state === 'compacting' ? w.compacting : w.compact}
            </Button>
          </div>
          <div aria-hidden className="mt-2.5 flex h-2.5 gap-px overflow-hidden rounded-full bg-well">
            {parts.map((part) => (
              <i key={part.id} style={{ flex: `${part.tokens} 0 0`, background: colorOf(part) }}
                className={`min-w-0.5 transition-opacity duration-150 ${pointed !== undefined && pointed !== part.id ? 'opacity-30' : ''}`} />
            ))}
          </div>
          {typeof state === 'object' && <p role="status" className="mt-2 text-xs text-pretty text-text-secondary">{state.said}</p>}
          <ContextSections budget={known} parts={parts} onPoint={setPointed} />
        </>
      )}
    </>
  );
}
