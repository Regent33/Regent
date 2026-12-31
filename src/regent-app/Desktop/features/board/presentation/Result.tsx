'use client';
// What came of a card, and the two answers to it: good, or once more with a few
// words about what should be different. Both pages show it.
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { Markdown } from '@/shared/ui/Markdown';
import type { Board } from '../viewmodels/useBoard';
import type { Card } from '../domain/cards';
import { SMALL, Say } from './parts';
import { personName } from '@/shared/ui/personName';

// The box can open under the last line of the page.
const intoView = (box: HTMLDivElement | null) => void box?.scrollIntoView({ block: 'nearest' });

export function Result({ card, board, learns, closed = false }: {
  card: Card;
  board: Board;
  /** Its agent keeps what you say when you send it back. */
  learns: boolean;
  /** Only to be read. */
  closed?: boolean;
}) {
  const s = t().board.tasks;
  const [back, setBack] = useState(false);
  const stuck = card.status === 'blocked';
  return (
    <>
      {card.result !== undefined && !stuck && (
        <div className="mt-1 max-h-96 overflow-y-auto text-[13.5px] wrap-anywhere">
          <Markdown text={card.result} />
        </div>
      )}
      {(stuck || card.result === undefined) && <p className={`${SMALL} mt-1 text-pretty wrap-anywhere`}>{card.error ?? s.noAnswer}</p>}
      {closed ? null : back ? (
        <div className="mt-3" ref={intoView}>
          <Say
            autoFocus
            label={s.different}
            hint={learns && card.assignee !== undefined ? s.remembers(personName(card.assignee)) : undefined}
            button={s.sendBack}
            placeholder={s.differentPlaceholder}
            onSay={(words) => board.sendBack(card.id, words)}
            onCancel={() => setBack(false)}
          />
        </div>
      ) : (
        <div className="mt-3 flex flex-wrap gap-2">
          {card.status === 'in_review' && (
            <Button size="sm" onClick={() => void board.act('accept', card.id)}>
              {s.accept}
            </Button>
          )}
          {stuck && (
            <Button size="sm" onClick={() => void board.act('start', card.id)}>
              {s.again}
            </Button>
          )}
          {card.assignee !== undefined && (
            <Button size="sm" variant="secondary" onClick={() => setBack(true)}>
              {s.sendBack}
            </Button>
          )}
        </div>
      )}
    </>
  );
}
