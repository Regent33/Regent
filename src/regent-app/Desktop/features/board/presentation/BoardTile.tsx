'use client';
// A card in its column: what is wanted, who does it, and what happens now. The
// whole of it opens the card and can be carried; Start is its own button. While
// several are picked, it is a box to tick.
import type { PointerEvent } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { CheckIcon } from '@/shared/ui/icons';
import { type Card, REGENT } from '../domain/cards';
import { WorkerPicture } from './parts';
import { personName } from '@/shared/ui/personName';

export function BoardTile({ card, carried, picked, onPointerDown, onOpen, onStart }: {
  card: Card;
  /** It is in somebody's hand. */
  carried: boolean;
  /** Ticked or not, while cards are picked; undefined otherwise. */
  picked?: boolean;
  onPointerDown: (e: PointerEvent<HTMLElement>, card: Card) => void;
  onOpen: () => void;
  onStart?: () => void;
}) {
  const s = t().board;
  const who = card.assignee;
  const now = card.running ? (card.activity ?? s.tasks.starting) : card.started ? s.tasks.next : undefined;
  return (
    <li
      className={`relative rounded-lg bg-surface-raised shadow-[inset_0_0_0_1px_var(--stroke-secondary)] ${
        carried ? 'pointer-events-none z-20 shadow-(--shadow-thumb) ring-1 ring-stroke-secondary' : 'transition-[translate] duration-200 ease-(--ease-out)'
      }`}
      onPointerDown={picked === undefined ? (e) => onPointerDown(e, card) : undefined}
    >
      {picked !== undefined && (
        <span
          aria-hidden
          className={`pointer-events-none absolute top-2 right-2 z-10 grid size-5 place-items-center rounded-full ${
            picked ? 'bg-accent text-on-accent' : 'bg-surface-raised shadow-[inset_0_0_0_1.5px_var(--stroke-primary)]'
          }`}
        >
          {picked && <CheckIcon className="size-3.5" />}
        </span>
      )}
      <button
        type="button"
        role={picked === undefined ? undefined : 'checkbox'}
        aria-checked={picked}
        className={`block w-full rounded-lg px-3 pt-2.5 text-left select-none ${picked === undefined ? '' : 'pr-9'} ${onStart === undefined ? 'pb-2.5' : 'pb-1.5'} ${carried ? 'cursor-grabbing' : 'cursor-pointer hover:bg-hover'}`}
        onClick={onOpen}
      >
        <span className="line-clamp-3 text-[13.5px] leading-[1.4] font-medium text-pretty text-text-primary wrap-anywhere">{card.title}</span>
        {now !== undefined && <span className="mt-1 block truncate text-xs text-accent-hover">{now}</span>}
        {who !== undefined && (
          <span className="mt-2 flex min-w-0 items-center gap-1.75">
            <span className="grid h-7 w-7 shrink-0 place-items-center overflow-hidden">
              <WorkerPicture name={who} px={2} />
            </span>
            <span className="truncate text-xs text-text-secondary">{who === REGENT ? s.kanban.regent : personName(who)}</span>
          </span>
        )}
      </button>
      {onStart !== undefined && (
        <div className="px-2 pb-2" onPointerDown={(e) => e.stopPropagation()}>
          <Button size="sm" variant="secondary" onClick={onStart}>
            {s.tasks.start}
          </Button>
        </div>
      )}
    </li>
  );
}
