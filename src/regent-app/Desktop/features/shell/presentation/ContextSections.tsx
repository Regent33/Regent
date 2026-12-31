'use client';
// The headings of the context window that fold: what fills it, and the biggest tools,
// memories and skills. How they were left stays until Regent closes.
import { type ReactNode, useId } from 'react';
import { t } from '@/shared/i18n/t';
import { createStore, useStore } from '@/shared/state/store';
import { ChevronDownIcon } from '@/shared/ui/icons';
import { toolName } from '@/shared/ui/toolName';
import { compact } from '@/shared/utils/compact';
import { biggest, type Budget, type Entry, type Part, percent } from '../../../../../shared/contracts/contextShare';

/** What is not filled takes the colours of an empty bar. */
export const colorOf = (part: Part): string => part.color ?? (part.id === 'kept' ? 'var(--track)' : 'var(--stroke-secondary)');

const unfolded = createStore<Readonly<Record<string, boolean>>>({ all: true });

function Section({ id, name, sum, children }: { id: string; name: string; sum: ReactNode; children: ReactNode }) {
  const open = useStore(unfolded, (s) => s[id] === true);
  const body = useId();
  return (
    <section className="border-t border-stroke-tertiary first:border-t-0">
      <button type="button" aria-expanded={open} aria-controls={body} onClick={() => unfolded.setState({ [id]: !open })}
        className="flex w-full cursor-pointer items-center gap-1.5 py-2.5 text-left text-[13px] text-text-primary">
        <ChevronDownIcon className={`size-3.5 shrink-0 text-text-tertiary transition-transform duration-150 ${open ? '' : '-rotate-90'}`} />
        <span className="flex-1 font-semibold">{name}</span>
        <span className="text-xs text-text-tertiary tabular-nums">{sum}</span>
      </button>
      {open && <ul id={body} className="pb-2">{children}</ul>}
    </section>
  );
}

const NUMBER = 'w-14 shrink-0 text-right text-text-tertiary tabular-nums';

function Line({ name, tokens, share, swatch, onPoint }: { name: string; tokens: number; share?: number; swatch?: string; onPoint?: (on: boolean) => void }) {
  return (
    <li className="-mx-1.5 flex items-center gap-2 rounded-md px-1.5 py-1 text-[13px] text-text-secondary hover:bg-hover hover:text-text-primary"
      onMouseEnter={() => onPoint?.(true)} onMouseLeave={() => onPoint?.(false)}>
      {swatch !== undefined && <span aria-hidden className="size-2.5 shrink-0 rounded-[3px]" style={{ background: swatch }} />}
      <span className="min-w-0 flex-1 truncate" title={name}>{name}</span>
      <span className={NUMBER}>{compact(tokens)}</span>
      {share !== undefined && <span className={NUMBER}>{percent(share)}</span>}
    </li>
  );
}

export function ContextSections({ budget, parts, onPoint }: { budget: Budget; parts: readonly Part[]; onPoint: (id: string | undefined) => void }) {
  const w = t().commands.use;
  const names: Readonly<Record<string, string>> = { ...w.parts, free: w.free, kept: w.kept };
  const lists: readonly (readonly [string, string, readonly Entry[] | undefined])[] = [
    ['tools', w.biggestTools, budget.tools?.map((tool) => ({ ...tool, name: toolName(tool.name) }))],
    ['memory', w.parts.memory, budget.lists?.memory],
    ['skills', w.parts.skills, budget.lists?.skills],
  ];
  return (
    <div className="mt-2">
      {parts.length === 0 ? (
        <p className="py-2 text-xs text-pretty text-text-secondary">{w.later}</p>
      ) : (
        <Section id="all" name={w.whatFills} sum={<><span className="inline-block w-14 text-right">{w.tokens}</span><span className="inline-block w-16 text-right">%</span></>}>
          {parts.map((part) => (
            <Line key={part.id} name={names[part.id] ?? part.id} tokens={part.tokens} share={part.share}
              swatch={colorOf(part)} onPoint={(on) => onPoint(on ? part.id : undefined)} />
          ))}
        </Section>
      )}
      {lists.map(([id, name, entries]) =>
        entries === undefined || entries.length === 0 ? null : (
          <Section key={id} id={id} name={name} sum={compact(entries.reduce((sum, e) => sum + e.est_tokens, 0))}>
            {biggest(entries, w.others).map((entry, i) => <Line key={i} name={entry.name} tokens={entry.est_tokens} />)}
          </Section>
        ),
      )}
      {budget.compact_at ? <p className="pt-1 text-xs text-pretty text-text-tertiary">{w.shortens(compact(budget.compact_at))} {w.staysInChat}</p> : null}
    </div>
  );
}
