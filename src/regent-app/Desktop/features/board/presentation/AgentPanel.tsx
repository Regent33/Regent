'use client';
// One agent: who it is, and behind three tabs its tasks, its memory and its
// set-up. A new one starts with the set-up alone.
import { useEffect, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Segmented } from '@/shared/ui/Segmented';
import { NamedPicture } from '@/shared/ui/shades/NamedPicture';
import type { AgentDef } from '../domain/agentEditor';
import type { AgentsState } from '../viewmodels/useAgents';
import { useAgentEditor } from '../viewmodels/useAgentEditor';
import type { Board } from '../viewmodels/useBoard';
import { AgentForm } from './AgentForm';
import { AgentMemory } from './AgentMemory';
import { AgentTasks } from './AgentTasks';
import { CARD, Problem, SMALL } from './parts';
import { personName } from '@/shared/ui/personName';

type Tab = 'tasks' | 'memory' | 'setup';

export function AgentPanel({ agent, agents, board, alone }: { agent: AgentDef; agents: AgentsState; board: Board; alone: boolean }) {
  const s = t().board.agents;
  const { waiting = 0, kept = 0 } = agent.notes ?? {};
  const open = board.cards.filter((card) => card.assignee === agent.name && card.status !== 'done').length;
  // The tab with something to decide comes first.
  const [tab, setTab] = useState<Tab>(() => (waiting > 0 && open === 0 ? 'memory' : 'tasks'));
  return (
    <section aria-label={personName(agent.name)} className={`${CARD} min-w-0 px-6 pt-5 pb-6`}>
      <header className="flex items-center gap-4.5">
        <NamedPicture owner="agent" name={agent.name} px={5} alive centred />
        <div className="min-w-0">
          <h2 className="truncate text-2xl font-[640] tracking-[-0.022em] text-text-primary">{personName(agent.name)}</h2>
          <p className={`${SMALL} text-pretty`}>{agent.description === '' ? s.plain : agent.description}</p>
        </div>
      </header>
      <Segmented<Tab>
        label={s.aboutOne(personName(agent.name))}
        className="mt-5"
        value={tab}
        onChange={setTab}
        options={[
          { id: 'tasks', label: s.tabs.tasks, count: open || undefined },
          { id: 'memory', label: s.tabs.memory, count: waiting + kept || undefined },
          { id: 'setup', label: s.tabs.setup },
        ]}
      />
      {/* The form says its own beside Save. */}
      <Problem text={(tab === 'setup' ? undefined : agents.error) ?? board.error} />
      {board.note !== undefined && (
        <p role="status" className={`${SMALL} mt-2`}>
          {board.note}
        </p>
      )}
      <div className="mt-5">
        {tab === 'tasks' && <AgentTasks agent={agent} board={board} alone={alone} />}
        {tab === 'memory' && <AgentMemory agent={agent} agents={agents} />}
        {tab === 'setup' && <SetUp agent={agent} agents={agents} />}
      </div>
    </section>
  );
}

/** The form of an agent; without one, for a new one. */
export function SetUp({ agent, agents, onDone }: { agent?: AgentDef; agents: AgentsState; onDone?: (name?: string) => void }) {
  const editor = useAgentEditor(agents.agents);
  const name = agent?.name;
  // Opened once for each agent: later changes from elsewhere are the editor's to weigh.
  useEffect(() => {
    if (agent === undefined) editor.openNew();
    else editor.open(agent);
  }, [name]);
  if (editor.draft === null) return null;
  return (
    <>
      <Problem text={editor.error} />
      <AgentForm vm={agents} editor={editor} draft={editor.draft} onDone={() => onDone?.(editor.draft?.name)} />
    </>
  );
}
