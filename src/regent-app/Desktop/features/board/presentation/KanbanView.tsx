'use client';
// Kanban: every task for you and your agents, in the column it stands in. Carry
// a card to another column, or open it.
import { useCallback, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ErrorState } from '@/shared/ui/ErrorState';
import { AddIcon } from '@/shared/ui/iconsPages';
import { PageFrame, Skeleton } from '@/shared/ui/PageFrame';
import { usePresence } from '@/shared/ui/usePresence';
import { useAgents } from '../viewmodels/useAgents';
import { COLUMNS, inColumn } from '../domain/cards';
import { useAlone } from '../viewmodels/useAlone';
import { useBoard } from '../viewmodels/useBoard';
import { useCardDrag } from '../viewmodels/useCardDrag';
import { usePicked } from '../viewmodels/usePicked';
import { AloneSwitch } from './AloneSwitch';
import { BoardTile } from './BoardTile';
import { CardSheet } from './CardSheet';
import { NewTask } from './NewTask';
import { PickBar } from './PickBar';

export function KanbanView() {
  const s = t().board.kanban;
  const board = useBoard();
  const agents = useAgents();
  const alone = useAlone();
  const [open, setOpen] = useState<string>();
  const [making, setMaking] = useState(false);
  const picked = usePicked(board.cards);
  const { ids, start } = picked;
  const drag = useCardDrag(
    useCallback((card, column) => void board.put(card, column), [board.put]),
    useCallback((held) => start(held.id), [start]),
  );
  const card = board.cards.find((one) => one.id === open);
  const sheet = usePresence(card);
  const maker = usePresence(making || undefined);
  const names = agents.agents.map((agent) => agent.name);
  const top = ids !== undefined ? <PickBar board={board} picked={picked} /> : (
    <div className="flex flex-wrap items-center gap-x-8 gap-y-3">
      <Button onClick={() => setMaking(true)}>
        <AddIcon className="size-4" />
        {s.add}
      </Button>
      <AloneSwitch alone={alone} />
      {board.cards.length > 0 && (
        <Button variant="secondary" className="ml-auto" onClick={() => start()}>
          {s.pick.select}
        </Button>
      )}
    </div>
  );
  return (
    <PageFrame wide title={s.title} about={s.about} action={top}>
      {board.error !== undefined && open === undefined && <ErrorState compact description={board.error} />}
      <div className="-mx-1 grid auto-cols-[minmax(176px,1fr)] grid-flow-col items-start gap-3 overflow-x-auto px-1 pb-3">
        {COLUMNS.map((column) => {
          const cards = inColumn(board.cards, column);
          const over = drag.carrying?.over === column && board.cards.find((one) => one.id === drag.carrying?.id)?.status !== column;
          return (
            <section
              key={column}
              data-column={column}
              aria-label={s.columns[column]}
              className={`card-paper flex min-h-64 min-w-0 flex-col rounded-xl p-2 transition-shadow duration-150 ${over ? 'shadow-[inset_0_0_0_1.5px_var(--accent)]' : ''}`}
            >
              <h2 className="flex items-baseline gap-1.5 px-1.5 pt-1 pb-2.5 text-[13px] font-[580] text-text-primary">
                {s.columns[column]}
                {cards.length > 0 && <span className="font-normal text-text-secondary tabular-nums">{cards.length}</span>}
              </h2>
              <ul className="flex flex-col gap-2">
                {board.loading && board.cards.length === 0 && column === 'todo' && <Skeleton className="h-20" />}
                {cards.map((one) => (
                  <BoardTile
                    key={one.id}
                    card={one}
                    carried={drag.carrying?.id === one.id}
                    onPointerDown={drag.onPointerDown}
                    picked={ids?.has(one.id)}
                    onOpen={() => {
                      if (drag.wasDragged()) return;
                      if (ids === undefined) setOpen(one.id);
                      else picked.toggle(one.id);
                    }}
                    onStart={ids === undefined && one.status === 'todo' && one.assignee !== undefined && !one.started && !alone.on ? () => void board.act('start', one.id) : undefined}
                  />
                ))}
              </ul>
              {cards.length === 0 && !board.loading && <p className="px-1.5 pb-2 text-[13px] text-pretty text-text-secondary">{s.empty[column]}</p>}
            </section>
          );
        })}
      </div>
      {sheet.shown !== undefined && (
        <CardSheet
          key={sheet.shown.id}
          card={sheet.shown}
          closing={sheet.closing}
          board={board}
          names={names}
          learns={agents.agents.find((agent) => agent.name === sheet.shown?.assignee)?.learns !== false}
          onClose={() => setOpen(undefined)}
        />
      )}
      {maker.shown !== undefined && <NewTask board={board} names={names} closing={maker.closing} onClose={() => setMaking(false)} />}
    </PageFrame>
  );
}
