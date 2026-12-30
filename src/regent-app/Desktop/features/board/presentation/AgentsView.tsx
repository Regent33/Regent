'use client';
// Agents: at the left who there is and what each one is doing, at the right one
// of them. `?who=<name>` opens that one.
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import { useSearchParams } from '@/shared/infrastructure/router/adapter';
import { ErrorState } from '@/shared/ui/ErrorState';
import { AddIcon } from '@/shared/ui/iconsPages';
import { PageFrame, Skeleton } from '@/shared/ui/PageFrame';
import { RailGlide } from '@/shared/ui/RailGlide';
import { NamedPicture } from '@/shared/ui/shades/NamedPicture';
import type { AgentDef } from '../domain/agentEditor';
import { useAgents } from '../viewmodels/useAgents';
import type { Card } from '../domain/cards';
import { useAlone } from '../viewmodels/useAlone';
import { useBoard } from '../viewmodels/useBoard';
import { AgentPanel, SetUp } from './AgentPanel';
import { AloneSwitch } from './AloneSwitch';
import { CARD } from './parts';
import { personName } from '@/shared/ui/personName';

/** What an agent wants from you, or else what it is doing; `asks`: it is yours to do. */
function state(agent: AgentDef, cards: readonly Card[]): { text: string; asks: boolean } {
  const s = t().board.agents.state;
  const own = cards.filter((card) => card.assignee === agent.name);
  const count = (status: Card['status']) => own.filter((card) => card.status === status).length;
  if (count('in_review') > 0) return { text: s.look(count('in_review')), asks: true };
  if (count('blocked') > 0) return { text: s.stuck(count('blocked')), asks: true };
  const notes = agent.notes?.waiting ?? 0;
  if (notes > 0) return { text: s.decide(notes), asks: true };
  return { text: own.find((card) => card.running)?.title ?? s.free, asks: false };
}

export function AgentsView() {
  const s = t().board.agents;
  const agents = useAgents();
  const board = useBoard();
  const alone = useAlone();
  const asked = useSearchParams().get('who');
  const [who, setWho] = useState(asked);
  const [making, setMaking] = useState(false);
  const all = agents.agents;
  const one = all.find((agent) => agent.name === who) ?? all[0];
  const blank = making || (all.length === 0 && !agents.loading);
  const row = 'relative flex w-full cursor-pointer items-center gap-3 rounded-lg px-2.5 py-2 text-left transition-[scale] duration-150 active:scale-[0.985]';
  return (
    <PageFrame title={s.title} about={s.about}>
      <div className="mb-7">
        <AloneSwitch alone={alone} here />
      </div>
      {agents.error !== undefined && all.length === 0 && <ErrorState compact description={agents.error} />}
      <div className="grid grid-cols-[248px_minmax(0,1fr)] items-start gap-6 max-[1020px]:grid-cols-[204px_minmax(0,1fr)] max-[1020px]:gap-4">
        <nav aria-label={s.title} className="on-paper relative flex flex-col gap-0.5">
          <RailGlide on={`${blank} ${one?.name} ${all.length}`} radius="rounded-lg" className="bg-well" />
          {agents.loading && <Skeleton className="h-14.5" />}
          {all.map((agent) => {
            const now = state(agent, board.cards);
            return (
              <button
                key={agent.name}
                type="button"
                aria-current={agent === one && !blank ? 'page' : undefined}
                className={row}
                onClick={() => {
                  setWho(agent.name);
                  setMaking(false);
                }}
              >
                <NamedPicture owner="agent" name={agent.name} px={3} alive />
                <span className="min-w-0 flex-1">
                  <b className="block truncate font-semibold text-text-primary">{personName(agent.name)}</b>
                  <span className={`block truncate text-[13px] ${now.asks ? 'font-[550] text-accent-hover' : 'text-text-secondary'}`}>{now.text}</span>
                </span>
              </button>
            );
          })}
          <button type="button" aria-current={blank ? 'page' : undefined} className={`${row} text-text-secondary hover:text-text-primary`} onClick={() => setMaking(true)}>
            <span className="grid size-10.5 shrink-0 place-items-center rounded-xl shadow-[inset_0_0_0_1.5px_var(--stroke-secondary)]">
              <AddIcon className="size-4.5" />
            </span>
            <b className="font-semibold">{s.newOne}</b>
          </button>
        </nav>
        {blank ? (
          <section aria-label={s.newOne} className={`${CARD} min-w-0 px-6 pt-5 pb-6`}>
            <h2 className="mb-1 text-2xl font-[640] tracking-[-0.022em] text-text-primary">{s.newOne}</h2>
            <p className="mb-4 max-w-[62ch] text-[13px] text-pretty text-text-secondary">{s.newAbout}</p>
            <SetUp
              agents={agents}
              onDone={(name) => {
                setMaking(false);
                setWho(name ?? null);
              }}
            />
          </section>
        ) : (
          one !== undefined && <AgentPanel key={one.name} agent={one} agents={agents} board={board} alone={alone.on} />
        )}
      </div>
    </PageFrame>
  );
}
