'use client';
// The cards that were put away, the latest first, with the way back to the column each
// one stood in.
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ErrorState } from '@/shared/ui/ErrorState';
import { Skeleton } from '@/shared/ui/PageFrame';
import { personName } from '@/shared/ui/personName';
import { whenText } from '@/shared/utils/when';
import { type Card, REGENT } from '../domain/cards';
import type { Board } from '../viewmodels/useBoard';
import type { Cards } from '../viewmodels/useCards';
import { SMALL, WorkerPicture } from './parts';

export function ArchiveList({ away, board, onOpen }: {
  away: Cards;
  board: Board;
  onOpen: (id: string) => void;
}) {
  const s = t().board.kanban;
  const { cards, loading, error } = away;
  if (error !== undefined) return <ErrorState compact description={error} />;
  if (cards.length === 0) return loading ? <Skeleton className="h-20" /> : <p className={SMALL}>{t().shell.chats.noArchived}</p>;
  const from = (card: Card) => {
    const who = card.assignee === undefined ? [] : [card.assignee === REGENT ? s.regent : personName(card.assignee)];
    return [s.archive.from(s.columns[card.status]), ...who].join(', ');
  };
  const now = new Date();
  return (
    <ul className="card-paper divide-y divide-stroke-tertiary rounded-xl px-2">
      {cards.map((card) => (
        <li key={card.id} className="flex items-center gap-3 py-1.5">
          <button
            type="button"
            className="flex min-w-0 flex-1 cursor-pointer items-center gap-3 rounded-lg px-2 py-1.5 text-left hover:bg-hover"
            onClick={() => onOpen(card.id)}
          >
            <span className="grid h-7 w-7 shrink-0 place-items-center overflow-hidden">
              {card.assignee !== undefined && <WorkerPicture name={card.assignee} px={2} />}
            </span>
            <span className="min-w-0 flex-1">
              <span className="block truncate text-[13.5px] font-medium text-text-primary">{card.title}</span>
              <span className={`block truncate ${SMALL}`}>{from(card)}</span>
            </span>
            <span className="shrink-0 text-xs text-text-tertiary">{whenText(new Date(card.updatedAt * 1000), now)}</span>
          </button>
          <Button size="sm" variant="secondary" className="mr-2" onClick={() => void board.act('unarchive', card.id)}>
            {s.archive.putBack}
          </Button>
        </li>
      ))}
    </ul>
  );
}
