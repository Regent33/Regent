// The chat's subcommand-aware slash handlers (`/kanban create …`,
// `/agents show …`): each maps a CLI shape onto the matching deacon RPC. Split
// from localCommands (file-size rule).
import { type Row, call, listOf, str } from '@/features/chat/data/commandRpc';
import { t } from '@/shared/i18n/t';

// Subcommand-aware handlers (args pre-tokenized, quotes honored). Each maps a
// CLI shape onto the matching deacon RPC — no model round-trip.
export const SUB_HANDLERS: Record<string, (pos: string[], flags: Record<string, string>) => Promise<string>> = {
  'model list': async () => listOf(await call('model.list')),
  'agents show': async ([name]) => listOf(await call('agents.show', { name })),
  'agents create': agentsSet,
  'agents add': agentsSet,
  'agents edit': agentsEdit,
  'agents task': async ([name, ...words]) => {
    const title = words.join(' ');
    const { id } = (await call('kanban.create', { title, agent: name })) as Row;
    await call('kanban.start', { id });
    return t().commands.agentHas(name ?? '', title);
  },
  'agents memory': async ([name]) => {
    const { notes } = (await call('agents.notes', { name })) as { notes: { content: string }[] };
    if (notes.length === 0) return t().board.memory.empty;
    return `**${t().board.memory.title(name ?? '')}**\n\n${notes.map((note) => `- ${note.content}`).join('\n')}`;
  },
  'agents remove': async ([name]) => {
    await call('agents.remove', { name });
    return t().commands.agentRemoved(name ?? '');
  },
  'kanban create': async (pos, flags) => {
    const v = (await call('kanban.create', {
      title: pos.join(' '),
      agent: flags.agent ?? flags.assignee,
    })) as Row;
    return t().commands.taskCreated(str(v.id), pos.join(' '));
  },
  'kanban show': async ([id]) => listOf(await call('kanban.show', { id })),
  'kanban assign': async ([id, worker]) => {
    await call('kanban.assign', { id, worker });
    return t().commands.taskAssigned(id ?? '', worker ?? '');
  },
  // An agent's card is done by its agent; one without is yours, and you began it.
  'kanban start': async ([id]) => {
    const card = (await call('kanban.show', { id })) as Row;
    if (str(card.assignee) === '') await call('kanban.set_status', { id, status: 'in_progress' });
    else sure(await call('kanban.start', { id }));
    return t().commands.taskNow(id ?? '', t().commands.taskStates.in_progress);
  },
  'kanban stop': async ([id]) => {
    sure(await call('kanban.stop', { id }));
    return t().commands.taskNow(id ?? '', t().commands.taskStates.blocked);
  },
  'kanban accept': async ([id]) => {
    sure(await call('kanban.accept', { id }));
    return t().commands.taskNow(id ?? '', t().commands.taskStates.done);
  },
  'kanban back': async ([id, ...words]) => {
    sure(await call('kanban.send_back', { id, words: words.join(' ') }));
    return t().commands.taskNow(id ?? '', t().commands.taskStates.in_progress);
  },
  'kanban tell': async ([id, ...words]) => {
    sure(await call('kanban.tell', { id, text: words.join(' ') }));
    return t().board.tasks.told;
  },
  'kanban remove': async ([id]) => {
    sure(await call('kanban.remove', { id }));
    return t().commands.taskRemoved(id ?? '');
  },
  'kanban archive': async ([id]) => {
    sure(await call('kanban.archive', { id }));
    return t().commands.taskNow(id ?? '', t().shell.chats.archived);
  },
  'kanban unarchive': async ([id]) => {
    sure(await call('kanban.unarchive', { id }));
    return t().commands.taskNow(id ?? '', t().board.kanban.title);
  },
  'memory pending': async () => listOf(await call('memory.pending')),
  'skills view': async ([name]) => {
    const v = (await call('skills.view', { name })) as Row;
    return `**${str(v.name) || name}**\n\n${str(v.body) || listOf(v)}`;
  },
  'providers models': async ([name]) => listOf(await call('providers.models', { name })),
  'providers test': async ([name]) => listOf(await call('providers.test', { name })),
  'config show': async () => listOf(await call('config.get')),
  'config set': async ([path, ...rest]) => {
    await call('config.set', { path, value: parseConfigValue(rest.join(' ')) });
    return t().commands.configSet(path ?? '');
  },
  'mom run': async ([name, ...brief]) => {
    const v = (await call('mom.run', { name, brief: brief.join(' ') })) as Row;
    return str(v.synthesis) || listOf(v);
  },
  'cron remove': async ([id]) => {
    await call('cron.remove', { id });
    return t().commands.cronRemoved(id ?? '');
  },
  'env list': async () => listOf(await call('env.list')),
  'voice status': async () => listOf(await call('voice.status')),
  'voice models': async () => listOf(await call('voice.models')),
  'persona show': async () => listOf(await call('persona.get')),
  'profile show': async () => listOf(await call('persona.get')),
};

/** The board says `ok: false` for a step that isn't possible now. */
function sure(answer: unknown): void {
  if ((answer as Row).ok === false) throw new Error(t().board.cantNow);
}

/** What isn't named stays: `agents.set` writes the whole agent. */
async function agentsEdit(pos: string[], flags: Record<string, string>): Promise<string> {
  const now = (await call('agents.show', { name: pos[0] })) as Row;
  return agentsSet(pos, {
    description: str(now.description),
    prompt: str(now.system_prompt),
    model: str(now.model),
    tools: str(now.tools),
    ...flags,
  });
}

async function agentsSet(pos: string[], flags: Record<string, string>): Promise<string> {
  const name = pos[0];
  const v = (await call('agents.set', {
    name,
    ...(flags.description !== undefined ? { description: flags.description } : {}),
    ...(flags.prompt !== undefined ? { system_prompt: flags.prompt } : {}),
    ...(flags.model !== undefined ? { model: flags.model } : {}),
    ...(flags.tools !== undefined ? { tools: flags.tools } : {}),
  })) as Row;
  return t().commands.agentSaved(str(v.name) || name || '');
}

/** Kanban status verbs share one RPC. */
export const KANBAN_STATUS: Record<string, 'in_review' | 'blocked' | 'todo' | 'done'> = {
  review: 'in_review',
  block: 'blocked',
  unblock: 'todo',
  complete: 'done',
};

/** Memory verbs sharing the `{id}` shape. */
const MEMORY_VERBS = ['approve', 'reject', 'pin', 'unpin', 'forget'] as const;
export const isMemoryVerb = (word: string): word is (typeof MEMORY_VERBS)[number] =>
  (MEMORY_VERBS as readonly string[]).includes(word);

/** A command's line in the language in use; the engine's own words for one the App doesn't know. */
export const whatItDoes = (name: string, engine: string): string =>
  (t().commands.what as Readonly<Record<string, string>>)[name] ?? engine;

/** Bare `2026-01-01`/numbers/bools parse typed; anything else stays a string. */
function parseConfigValue(raw: string): unknown {
  try {
    return JSON.parse(raw);
  } catch {
    return raw;
  }
}
