'use client';
// The Terminal tab: a strip of terminals down the right, each one a live shell.
// Every instance stays mounted — see TerminalInstance for why unmounting would
// kill the running process.
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { CloseIcon, PlusIcon } from '@/shared/ui/icons';
import { PillGlide } from '@/shared/ui/PillGlide';
import {
  NO_TERMINALS,
  activate,
  addTerminal,
  closeTerminal,
  ensureOne,
} from '@/features/workspace/domain/terminalTabs';
import { TerminalInstance } from '@/features/workspace/presentation/TerminalInstance';

export function TerminalTab({ sessionId }: { sessionId: string | undefined }) {
  const s = t().workspace.panel;
  // Opens with one terminal already running: making someone press "+" before
  // they can type is a step with no purpose.
  const [state, setState] = useState(() => ensureOne(NO_TERMINALS));

  const add = () => setState(addTerminal);
  const close = (id: number) => setState((current) => closeTerminal(current, id));

  return (
    <div className="flex h-full min-h-0">
      <div className="relative min-w-0 flex-1">
        {state.tabs.map((tab) => (
          <TerminalInstance
            key={tab.id}
            sessionId={sessionId}
            visible={tab.id === state.activeId}
            // The shell exited on its own (`exit`, or a crash). The tab stays so
            // the last output is still readable — closing it would delete the
            // evidence of why it died.
            onExit={() => undefined}
            onNewTerminal={add}
          />
        ))}
        {state.tabs.length === 0 && (
          <p className="p-3 text-xs text-text-tertiary">{s.noTerminals}</p>
        )}
      </div>

      {/* Down the right, like VS Code. Vertical so a long-running terminal's
          output keeps the full width. */}
      <div className="relative flex w-32 shrink-0 flex-col gap-0.5 p-1.5 pt-0">
        <PillGlide on={`${state.activeId} ${state.tabs.length}`} className="rounded-md bg-well" />
        {state.tabs.map((tab) => (
          <div
            key={tab.id}
            data-picked={tab.id === state.activeId || undefined}
            className={`group relative flex items-center gap-1 rounded-md px-2 py-1 text-xs ${
              tab.id === state.activeId
                ? 'text-text-primary'
                : 'text-text-secondary hover:bg-hover hover:text-text-primary'
            }`}
          >
            <button
              type="button"
              className="min-w-0 flex-1 cursor-pointer truncate text-left"
              aria-current={tab.id === state.activeId}
              onClick={() => setState((current) => activate(current, tab.id))}
            >
              {s.terminal} {tab.label}
            </button>
            <button
              type="button"
              aria-label={`${s.closeTerminal} ${tab.label}`}
              title={s.closeTerminal}
              // Always reachable, not hover-only: a hover-gated close is
              // unusable by keyboard and invisible on a touch screen.
              className="shrink-0 cursor-pointer text-text-tertiary hover:text-text-primary"
              onClick={() => close(tab.id)}
            >
              <CloseIcon className="size-3" />
            </button>
          </div>
        ))}
        {/* Under the last one, where the next will appear. */}
        <Button size="sm" variant="ghost" className="justify-start!" onClick={add}>
          <PlusIcon className="size-3" />
          {s.newTerminal}
        </Button>
      </div>
    </div>
  );
}
