'use client';
// What one agent remembers: tell it something, decide on what it learned from
// outside, read and forget its notes, and the two switches of its memory.
import { useId, useState } from 'react';
import { language, t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ConfirmDialog } from '@/shared/ui/ConfirmDialog';
import { Switch } from '@/shared/ui/Switch';
import { dayText } from '@/shared/utils/when';
import type { AgentDef } from '../domain/agentEditor';
import type { AgentsState } from '../viewmodels/useAgents';
import { type Note, useNotes } from '../viewmodels/useNotes';
import { Bin, Line, Part, Problem, SMALL, Say } from './parts';
import { personName } from '@/shared/ui/personName';

/** Where a note came from, in your language. */
function origin(note: Note): string {
  const s = t().board.memory.from;
  const about = note.about ?? undefined;
  if (note.outside !== null) return about === undefined ? s.regent : s.outside(about);
  if (note.source === 'owner') return s.owner;
  if (note.source === 'sent_back' && about !== undefined) return s.sentBack(about);
  return about === undefined ? s.someTask : s.task(about);
}

export function AgentMemory({ agent, agents }: { agent: AgentDef; agents: AgentsState }) {
  const s = t().board.memory;
  const memory = useNotes(agent.name);
  const [asking, setAsking] = useState(false);
  const waiting = memory.notes.filter((note) => note.waits);
  const kept = memory.notes.filter((note) => !note.waits);
  const count = (n: number) => n.toLocaleString(language());
  const day = (note: Note) => dayText(new Date(note.created_at * 1000), new Date());
  return (
    <>
      <Say label={s.tell(personName(agent.name))} button={s.remember} placeholder={s.example} onSay={memory.add} />
      <Problem text={memory.error} />
      {waiting.length > 0 && (
        <Part title={s.wants}>
          {waiting.map((note) => (
            <article key={note.id} className="rounded-lg bg-well px-4 py-3.5">
              <p className="max-w-[68ch] text-pretty text-text-primary wrap-anywhere">{note.content}</p>
              <p className={`${SMALL} mt-0.5 text-pretty`}>
                {origin(note)}. {s.decide}
              </p>
              <div className="mt-3 flex gap-2">
                <Button size="sm" onClick={() => void memory.keep(note.id)}>
                  {s.remember}
                </Button>
                <Button size="sm" variant="secondary" onClick={() => void memory.forget(note.id)}>
                  {s.no}
                </Button>
              </div>
            </article>
          ))}
        </Part>
      )}
      <Part title={s.title(personName(agent.name))}>
        {kept.length === 0 && !memory.loading && <p className={`${SMALL} max-w-[68ch] text-pretty`}>{s.empty}</p>}
        {kept.map((note) => (
          <Line key={note.id} whole title={note.content} about={`${origin(note)}, ${day(note)}`}>
            <Bin label={s.forget(note.content)} onClick={() => void memory.forget(note.id)} />
          </Line>
        ))}
        {memory.used > 0 && <p className="max-w-[68ch] pt-1 text-xs text-pretty text-text-tertiary">{s.room(count(memory.used), count(memory.limit))}</p>}
      </Part>
      <div className="mt-6 space-y-4 border-t border-stroke-tertiary pt-5">
        <Choice label={s.learns.label} about={s.learns.about} on={agent.learns !== false} disabled={agents.saving} set={(learns) => void agents.save({ ...agent, learns })} />
        <Choice label={s.reads.label} about={s.reads.about} on={agent.reads_owner === true} disabled={agents.saving} set={(reads_owner) => void agents.save({ ...agent, reads_owner })} />
      </div>
      {memory.notes.length > 0 && (
        <Button className="mt-5 -ml-2.75 text-danger!" variant="ghost" size="sm" onClick={() => setAsking(true)}>
          {s.forgetAll}
        </Button>
      )}
      {asking && (
        <ConfirmDialog
          title={s.forgetAllTitle(personName(agent.name))}
          description={s.forgetAllAbout}
          confirmLabel={s.forgetAll}
          cancelLabel={t().profiles.cancel}
          onCancel={() => setAsking(false)}
          onConfirm={() => {
            setAsking(false);
            void memory.forget();
          }}
        />
      )}
    </>
  );
}

function Choice({ label, about, on, disabled, set }: { label: string; about: string; on: boolean; disabled: boolean; set: (on: boolean) => void }) {
  const id = useId();
  return (
    <div className="flex items-center justify-between gap-6">
      <div className="min-w-0">
        <p className="text-[13px] font-[580] text-text-primary">{label}</p>
        <p id={id} className={`${SMALL} max-w-[60ch] text-pretty`}>
          {about}
        </p>
      </div>
      <Switch label={label} describedBy={id} checked={on} disabled={disabled} onChange={set} />
    </div>
  );
}
