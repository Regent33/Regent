'use client';
// One agent's tasks: a box to give it one, what waits for your verdict, what it
// works on, what comes next, and what is done.
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { whenText } from '@/shared/utils/when';
import type { AgentDef } from '../domain/agentEditor';
import { inColumn } from '../domain/cards';
import type { Board } from '../viewmodels/useBoard';
import { Bin, Line, Part, SMALL, Say } from './parts';
import { Result } from './Result';
import { personName } from '@/shared/ui/personName';

/** How many finished ones are shown; the board has all of them. */
const DONE_SHOWN = 5;

export function AgentTasks({ agent, board, alone }: { agent: AgentDef; board: Board; alone: boolean }) {
  const s = t().board.tasks;
  /** The task whose agent you are writing to. */
  const [telling, setTelling] = useState<string>();
  const own = board.cards.filter((card) => card.assignee === agent.name);
  const when = (seconds: number) => whenText(new Date(seconds * 1000), new Date());
  const verdict = [...inColumn(own, 'in_review'), ...inColumn(own, 'blocked')];
  const doing = inColumn(own, 'in_progress');
  const waiting = inColumn(own, 'todo');
  const done = inColumn(own, 'done');
  return (
    <>
      <Say
        label={s.give(personName(agent.name))}
        button={s.giveIt}
        placeholder={s.example}
        onSay={(title) => board.add({ title, agent: agent.name, start: true })}
      />
      {verdict.length > 0 && (
        <Part title={s.look}>
          {verdict.map((card) => (
            <article key={card.id} className="rounded-lg bg-well px-4 py-3.5">
              <div className="flex items-baseline justify-between gap-3">
                <b className="min-w-0 font-[580] text-pretty text-text-primary wrap-anywhere">{card.title}</b>
                <span className="shrink-0 text-xs text-text-tertiary">{when(card.updatedAt)}</span>
              </div>
              <Result card={card} board={board} learns={agent.learns !== false} />
            </article>
          ))}
        </Part>
      )}
      {doing.length > 0 && (
        <Part title={s.doing}>
          {doing.map((card) => (
            <div key={card.id}>
              <Line title={card.title} about={card.running ? (card.activity ?? s.starting) : undefined}>
                {card.running && (
                  <>
                    {telling !== card.id && (
                      <Button size="sm" variant="secondary" onClick={() => setTelling(card.id)}>
                        {s.tell}
                      </Button>
                    )}
                    <Button size="sm" variant="ghost" onClick={() => void board.act('stop', card.id)}>
                      {s.stop}
                    </Button>
                  </>
                )}
              </Line>
              {card.running && telling === card.id && (
                <div className="mt-1.5 mb-3">
                  <Say
                    autoFocus
                    label={s.tell}
                    button={s.tellIt}
                    placeholder={s.tellExample}
                    onSay={async (words) => {
                      const told = await board.tell(card.id, words);
                      if (told) setTelling(undefined);
                      return told;
                    }}
                    onCancel={() => setTelling(undefined)}
                  />
                </div>
              )}
            </div>
          ))}
        </Part>
      )}
      {waiting.length > 0 && (
        <Part title={s.waiting}>
          {waiting.map((card) => (
            <Line key={card.id} title={card.title} about={card.started ? s.next : undefined}>
              {card.started ? (
                <Button size="sm" variant="ghost" onClick={() => void board.act('stop', card.id)}>
                  {s.notNow}
                </Button>
              ) : (
                !alone && (
                  <Button size="sm" variant="secondary" onClick={() => void board.act('start', card.id)}>
                    {s.start}
                  </Button>
                )
              )}
              <Bin label={s.remove(card.title)} onClick={() => void board.act('remove', card.id)} />
            </Line>
          ))}
        </Part>
      )}
      {done.length > 0 && (
        <Part title={s.done}>
          {done.slice(0, DONE_SHOWN).map((card) => (
            <Line key={card.id} title={card.title}>
              <span className="shrink-0 text-xs text-text-tertiary">{when(card.updatedAt)}</span>
            </Line>
          ))}
        </Part>
      )}
      {own.length === 0 && !board.loading && <p className={`${SMALL} mt-5 text-pretty`}>{s.none(personName(agent.name))}</p>}
    </>
  );
}
