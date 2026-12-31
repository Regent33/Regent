'use client';
// A card, opened: who does it, what was asked, what happens now or what came of
// it, and where it stands. Everything the mouse can do on the board is here too.
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ConfirmDialog } from '@/shared/ui/ConfirmDialog';
import { Overlay } from '@/shared/ui/Overlay';
import { useEscape } from '@/shared/ui/useEscape';
import { SelectField } from '@/features/settings/presentation/primitives';
import { type Card, COLUMNS, type Column } from '../domain/cards';
import type { Board } from '../viewmodels/useBoard';
import { CardWords } from './CardWords';
import { Problem, SMALL, Say } from './parts';
import { Result } from './Result';
import { WhoField } from './WhoField';

export function CardSheet({ card, away, board, names, learns, closing, onClose }: {
  card: Card;
  /** It is in the archive: to be read, put back or removed. */
  away: boolean;
  board: Board;
  /** The agents there are. */
  names: readonly string[];
  learns: boolean;
  closing: boolean;
  onClose: () => void;
}) {
  const s = t().board;
  const [asking, setAsking] = useState(false);
  const [editing, setEditing] = useState(false);
  useEscape(onClose, !asking && !editing);
  const waits = card.status === 'todo' || card.status === 'blocked';
  const judged = card.status === 'in_review' || card.status === 'blocked';
  return (
    <Overlay small label={card.title} closeLabel={s.kanban.close} closing={closing} onClose={onClose}>
      <div className="min-h-0 overflow-y-auto px-7 pt-5.5 pb-6">
        <CardWords card={card} board={board} onEditing={setEditing} />
        {card.running && (
          <p role="status" className="mt-3 truncate text-[13px] text-accent-hover">
            {card.activity ?? s.tasks.starting}
          </p>
        )}
        {card.running && (
          <div className="mt-4">
            <Say label={s.tasks.tell} button={s.tasks.tellIt} placeholder={s.tasks.tellExample} onSay={(words) => board.tell(card.id, words)} />
          </div>
        )}
        {card.feedback !== undefined && <p className={`${SMALL} mt-3 text-pretty wrap-anywhere`}>{s.kanban.youSaid(card.feedback)}</p>}
        {(judged || card.result !== undefined) && !card.running && (
          <section className="mt-4 rounded-lg bg-well px-4 py-3.5">
            <h3 className="text-[13px] font-[580] text-text-primary">{card.status === 'blocked' ? s.kanban.stuck : s.kanban.result}</h3>
            <Result card={card} board={board} learns={learns} closed={away} />
          </section>
        )}
        {!away && <div className="mt-5 grid grid-cols-2 gap-4">
          <WhoField value={card.assignee ?? ''} names={names} disabled={!waits || card.running} onChange={(who) => void board.assign(card.id, who)} />
          <label className="block">
            <span className="text-sm font-medium text-text-primary">{s.kanban.moveTo}</span>
            <span className="mt-1 block">
              <SelectField
                label={s.kanban.moveTo}
                value={card.status}
                disabled={card.running}
                options={COLUMNS.map((column) => ({ value: column, label: s.kanban.columns[column] }))}
                onChange={(column) => void board.put(card, column as Column)}
              />
            </span>
          </label>
        </div>}
        <Problem text={board.error} />
        {board.note !== undefined && (
          <p role="status" className={`${SMALL} mt-2`}>
            {board.note}
          </p>
        )}
        <div className="mt-5 flex items-center gap-2">
          {away ? (
            <Button onClick={() => void board.act('unarchive', card.id).then((back) => back && onClose())}>{s.kanban.archive.putBack}</Button>
          ) : card.running || card.started ? (
            <Button variant="secondary" onClick={() => void board.act('stop', card.id)}>
              {card.running ? s.tasks.stop : s.tasks.notNow}
            </Button>
          ) : (
            card.status === 'todo' && card.assignee !== undefined && <Button onClick={() => void board.act('start', card.id)}>{s.tasks.start}</Button>
          )}
          {!away && (
            <Button variant="secondary" className="ml-auto" disabled={card.running} onClick={() => void board.archive([card.id]).then((gone) => gone && onClose())}>
              {t().shell.chats.archive}
            </Button>
          )}
          <Button variant="ghost" className={`text-danger! ${away ? 'ml-auto' : ''}`} disabled={card.running} onClick={() => setAsking(true)}>
            {s.kanban.remove}
          </Button>
        </div>
      </div>
      {asking && (
        <ConfirmDialog
          title={s.kanban.removeTitle}
          description={s.kanban.removeAbout}
          confirmLabel={s.kanban.remove}
          cancelLabel={t().profiles.cancel}
          onCancel={() => setAsking(false)}
          onConfirm={() => {
            setAsking(false);
            void board.act('remove', card.id).then((gone) => gone && onClose());
          }}
        />
      )}
    </Overlay>
  );
}
