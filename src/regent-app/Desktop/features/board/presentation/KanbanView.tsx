'use client';
// Kanban: every task for you and your agents, in the column it stands in. Carry
// a card to another column, or open it.
import { useCallback, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ErrorState } from '@/shared/ui/ErrorState';
import { ArrowLeftIcon } from '@/shared/ui/icons';
import { AddIcon } from '@/shared/ui/iconsPages';
import { ArchiveIcon } from '@/shared/ui/iconsShell';
import { PageFrame, Skeleton } from '@/shared/ui/PageFrame';
import { usePresence } from '@/shared/ui/usePresence';
import { useAgents } from '../viewmodels/useAgents';
import { COLUMNS, inColumn } from '../domain/cards';
import { useAlone } from '../viewmodels/useAlone';
import { useBoard } from '../viewmodels/useBoard';
import { useCardDrag } from '../viewmodels/useCardDrag';
import { useCards } from '../viewmodels/useCards';
import { usePicked } from '../viewmodels/usePicked';
import { ArchiveList } from './ArchiveList';
import { AloneSwitch } from './AloneSwitch';
import { BoardTile } from './BoardTile';
import { CardSheet } from './CardSheet';
import { NewTask } from './NewTask';
import { PickBar } from './PickBar';

export function KanbanView() {
  const s = t().board.kanban;
  const words = t().shell.chats;
  const board = useBoard();
  const agents = useAgents();
  const alone = useAlone();
  const [open, setOpen] = useState<string>();
  const [making, setMaking] = useState(false);
  const away = useCards(true);
  const [archive, setArchive] = useState(false);
  const picked = usePicked(board.cards);
  const { ids, start } = picked;
  const drag = useCardDrag(
    useCallback((card, column) => void board.put(card, column), [board.put]),
    useCallback((held) => start(held.id), [start]),
  );
  const card = (archive ? away : board).cards.find((one) => one.id === open);
  const sheet = usePresence(card);
  const maker = usePresence(making || undefined);
  const names = agents.agents.map((agent) => agent.name);
  const top = archive ? (
    <Button variant="secondary" onClick={() => setArchive(false)}>
      <ArrowLeftIcon className="size-4" />
      {s.archive.back}
    </Button>
  ) : ids !== undefined ? <PickBar board={board} picked={picked} /> : (
    <div className="flex w-full items-center gap-8">
      <Button className="shrink-0" onClick={() => setMaking(true)}>
        <AddIcon className="size-4" />
        {s.add}
      </Button>
      {/* Its line is longer while it is off: it breaks, and the buttons stay where they are. */}
      <div className="min-w-0 flex-1">
        <AloneSwitch alone={alone} />
      </div>
      <div className="flex shrink-0 gap-2">
        <Button variant="secondary" onClick={() => setArchive(true)}>
          <ArchiveIcon className="size-4" />
          {words.archived}
          {away.cards.length > 0 && <span className="font-normal text-text-secondary tabular-nums">{away.cards.length}</span>}
        </Button>
        {board.cards.length > 0 && (
          <Button variant="secondary" onClick={() => start()}>
            {s.pick.select}
          </Button>
        )}
      </div>
    </div>
  );
  return (
    <PageFrame wide title={archive ? words.archived : s.title} about={archive ? s.archive.about : s.about} action={top}>
      {board.error !== undefined && open === undefined && <ErrorState compact description={board.error} />}
      {board.lately.length > 0 && !archive && (
        <p role="status" className="-mt-2 mb-3 flex items-center gap-3 text-[13px] text-text-secondary">
          {s.archive.did(board.lately.length)}
          <Button size="sm" variant="secondary" onClick={board.undo}>
            {s.archive.putBack}
          </Button>
        </p>
      )}
      {archive ? <ArchiveList away={away} board={board} onOpen={setOpen} /> : (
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
                {column === 'done' && cards.length > 0 && ids === undefined && (
                  <button
                    type="button"
                    className="-my-1 ml-auto cursor-pointer rounded-md px-1.5 py-1 text-xs font-medium whitespace-nowrap text-text-secondary transition-[scale] duration-150 hover:bg-hover hover:text-text-primary active:scale-[0.97]"
                    onClick={() => void board.archive(cards.map((one) => one.id))}
                  >
                    {s.archive.all}
                  </button>
                )}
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
      )}
      {sheet.shown !== undefined && (
        <CardSheet
          key={sheet.shown.id}
          card={sheet.shown}
          closing={sheet.closing}
          away={archive}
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
