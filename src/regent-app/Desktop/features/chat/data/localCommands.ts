// CLI-parity slash commands: EVERY known command executes as direct deacon
// RPCs and renders locally in the transcript — a slash command never enters
// the model pipeline (bug 2026-07-13: unknown ones leaked to the model and
// the model "ran" them). Terminal-only commands answer with guidance instead.
import { type Row, call, listOf, rows, str } from '@/features/chat/data/commandRpc';
import { GATEKEEPER_HANDLERS } from '@/features/chat/data/gatekeeperCommands';
import { type Card, readCards } from '@/features/board/domain/cards';
import { isMemoryVerb, KANBAN_STATUS, SUB_HANDLERS, whatItDoes } from '@/features/chat/data/subCommands';
import { t } from '@/shared/i18n/t';
import { open } from '@/shared/state/overlays';
import { displayModel } from '@/shared/ui/displayModel';

export interface SlashInvocation {
  readonly name: string;
  readonly args: string;
}

/** `/name rest of args` → invocation; anything else → undefined. */
export function parseSlashCommand(text: string): SlashInvocation | undefined {
  const m = /^\/([a-z][a-z_-]*)(?:\s+([\s\S]*))?$/i.exec(text.trim());
  if (m === null) return undefined;
  return { name: m[1].toLowerCase(), args: (m[2] ?? '').trim() };
}

/** Shell-style tokenizer: whitespace splits, `"…"`/`'…'` group (quotes
 *  stripped) — create-style commands carry quoted, space-containing args. */
export function tokenize(line: string): string[] {
  const parts: string[] = [];
  let current = '';
  let quote: '"' | "'" | null = null;
  let any = false;
  for (const ch of line) {
    if (quote !== null) {
      if (ch === quote) quote = null;
      else current += ch;
    } else if (ch === '"' || ch === "'") {
      quote = ch;
      any = true;
    } else if (/\s/.test(ch)) {
      if (current !== '' || any) parts.push(current);
      current = '';
      any = false;
    } else {
      current += ch;
    }
  }
  if (current !== '' || any) parts.push(current);
  return parts;
}

/** `--key value` / `--key=value` flags + positionals from tokens. */
export function parseArgs(tokens: readonly string[]): {
  positionals: string[];
  flags: Record<string, string>;
} {
  const positionals: string[] = [];
  const flags: Record<string, string> = {};
  for (let i = 0; i < tokens.length; i++) {
    const t = tokens[i];
    if (t.startsWith('--')) {
      const eq = t.indexOf('=');
      if (eq > 2) {
        flags[t.slice(2, eq)] = t.slice(eq + 1);
      } else {
        const next = tokens[i + 1];
        if (next !== undefined && !next.startsWith('--')) {
          flags[t.slice(2)] = next;
          i++;
        } else {
          flags[t.slice(2)] = 'true';
        }
      }
    } else {
      positionals.push(t);
    }
  }
  return { positionals, flags };
}

const listed = (title: string, lines: string[]): string => `**${title}**\n\n${lines.join('\n')}`;

const HANDLERS: Record<string, (args: string) => Promise<string>> = {
  ...GATEKEEPER_HANDLERS,
  status: async () => {
    const { model, cron } = (await call('status.get')) as { model?: string; cron?: { jobs?: number; enabled?: number } };
    const w = t().commands;
    const { version } = (await call('version')) as Row;
    return `Regent ${str(version)}\n\n${w.model(displayModel(str(model)) || w.modelUnknown)}\n\n${w.cron}: ${cron?.enabled ?? 0}`;
  },
  version: async () => {
    const v = (await call('version')) as Row;
    return `Regent ${str(v.version) || '?'}`;
  },
  sessions: async () => {
    const list = rows(await call('session.list', { limit: 15 }));
    const w = t().commands;
    if (list.length === 0) return w.noSessions;
    const lines = list.map((s) => {
      const title = str(s.title) || str(s.id).slice(0, 8);
      const count = typeof s.message_count === 'number' ? `, ${w.messages(s.message_count)}` : '';
      return `- **${title}**: ${str(s.source) || 'chat'}${count} (\`${str(s.id)}\`)`;
    });
    return listed(w.sessions, lines);
  },
  model: async (args) => {
    // `/model fallback on|off|status`: the automatic-fallback switch, through
    // the same validated config.set as Settings and `regent model fallback`.
    const w = t().commands;
    const fallback = /^fallback(?:\s+(\S+))?$/i.exec(args);
    if (fallback) {
      const word = (fallback[1] ?? 'status').toLowerCase();
      // A typo must never reach model.set as a model id.
      if (!['on', 'off', 'status'].includes(word)) return w.fallbackUsage;
      if (word !== 'status') await call('config.set', { path: 'agents_defaults.auto_fallback', value: word === 'on' });
      const v = (await call('model.get')) as Row;
      return `${v.auto_fallback === false ? w.fallbackOff : w.fallbackOn} ${str(v.summary)}`.trim();
    }
    if (args === '') {
      const v = (await call('model.get')) as Row;
      return w.model(displayModel(str(v.model)) || w.modelUnknown);
    }
    const v = (await call('model.set', { model: args })) as Row;
    return `${w.modelSet(displayModel(str(v.model) || args))} ${str(v.note)}`.trim();
  },
  agents: async () => {
    const list = rows(await call('agents.list'));
    const w = t().commands;
    if (list.length === 0) return w.noAgents;
    const lines = list.map(
      (a) => `- **${str(a.name)}**: ${str(a.description) || w.noDescription}${str(a.model) !== '' ? ` (${str(a.model)})` : ''}`,
    );
    return listed(w.agents, lines);
  },
  cron: async () => {
    const list = rows(await call('cron.list'));
    const w = t().commands;
    if (list.length === 0) return w.noCron;
    const lines = list.map(
      (j) => `- **${str(j.name) || str(j.id)}**: \`${str(j.schedule)}\`${j.enabled === true ? '' : ` (${w.cronOff})`}`,
    );
    return listed(w.cron, lines);
  },
  skills: async () => {
    const list = rows(await call('skills.list'));
    if (list.length === 0) return t().commands.noSkills;
    return listed(t().commands.skills, list.map((s) => `- **${str(s.name)}**: ${str(s.description)}`));
  },
  tools: async () => {
    const list = rows(await call('tools.list'));
    return listed(`${t().commands.tools} (${list.length})`, list.map((tool) => `- \`${str(tool.name)}\``));
  },
  insights: async () => {
    // Says only that old counts can't be checked, and mostly that they can.
    const { legacy_usage_unverified: _, ...found } = (await call('insights.get')) as Row;
    return listOf(found);
  },
  kanban: async () => {
    const cards = readCards(await call('kanban.list'));
    const s = t().board.kanban;
    if (cards.length === 0) return s.empty.todo;
    const line = (card: Card) => `- **${card.title}**: ${s.columns[card.status]}${card.assignee === undefined ? '' : `, ${card.assignee}`} (\`${card.id}\`)`;
    return listed(s.title, cards.map(line));
  },
  swarm: async (args) => {
    const w = t().commands;
    const word = args.toLowerCase();
    if (word === 'on' || word === 'off') await call('config.set', { path: 'swarm.enabled', value: word === 'on' });
    else if (/^\d+$/.test(word)) await call('config.set', { path: 'swarm.agents', value: Number(word) });
    else if (word !== '' && word !== 'status') return w.swarmUsage;
    const { enabled = false, agents = 3 } = ((await call('config.get')) as { swarm?: { enabled?: boolean; agents?: number } }).swarm ?? {};
    return enabled ? w.swarmOn(agents) : w.swarmOff(agents);
  },
  help: async () => {
    const list = rows(await call('commands.list'));
    return listed(t().commands.list, list.map((c) => `- \`/${str(c.name)}\`: ${whatItDoes(str(c.name), str(c.description))}`));
  },
};

// These own a terminal/process (wizards, servers, process control, local
// config-file edits) — honest guidance beats silently handing them to the model.
const TERMINAL_ONLY = new Set([
  'setup', 'gateway', 'migrate', 'call', 'debug', 'doctor', 'auth', 'space', 'code', 'chat',
]);

/** These have a page in Settings: on their own they open it. */
const PAGE = {
  config: 'advanced',
  keys: 'apiKeys',
  providers: 'apiKeys',
  logs: 'logs',
  mcp: 'mcp',
  memory: 'memory',
  security: 'safety',
  voice: 'voice',
} as const;

/** True when the command executes locally (never reaches the model). */
export function isLocalCommand(name: string): boolean {
  return (
    name in HANDLERS ||
    TERMINAL_ONLY.has(name) ||
    name in PAGE ||
    ['mom', 'env', 'profile', 'persona', 'soul', 'about'].includes(name)
  );
}

/** Run a local command; errors render as text so the exchange always ends. */
export async function runLocalCommand(cmd: SlashInvocation): Promise<string> {
  const w = t().commands;
  try {
    if (TERMINAL_ONLY.has(cmd.name)) {
      const full = `regent ${cmd.name} ${cmd.args}`.trim();
      return w.terminal(cmd.name, full);
    }
    if (cmd.name in PAGE && (cmd.args === '' || !['config', 'providers', 'memory', 'voice'].includes(cmd.name))) {
      const page = PAGE[cmd.name as keyof typeof PAGE];
      open('settings', page);
      return w.opened(t().settings.sections[page]);
    }
    const tokens = tokenize(cmd.args);
    const sub = (tokens[0] ?? '').toLowerCase();
    const key = `${cmd.name} ${sub}`;
    const { positionals, flags } = parseArgs(tokens.slice(1));
    if (key in SUB_HANDLERS) return await SUB_HANDLERS[key](positionals, flags);
    if (cmd.name === 'kanban' && sub in KANBAN_STATUS) {
      await call('kanban.set_status', { id: positionals[0], status: KANBAN_STATUS[sub] });
      return w.taskNow(positionals[0] ?? '', w.taskStates[KANBAN_STATUS[sub]]);
    }
    if (cmd.name === 'memory' && isMemoryVerb(sub)) {
      await call(`memory.${sub}`, { id: positionals[0] });
      return w.memoryDone[sub](positionals[0] ?? '');
    }
    if (cmd.name === 'skills' && (sub === 'opt-out' || sub === 'opt-in')) {
      await call(`skills.${sub.replace('-', '_')}`, { name: positionals[0] });
      return (sub === 'opt-out' ? w.skillAway : w.skillBack)(positionals[0] ?? '');
    }
    if (cmd.name === 'mom') {
      // list is config-backed; create/remove edit config.yaml → terminal.
      if (sub === '' || sub === 'list') {
        const cfg = (await call('config.get')) as Row;
        const mom = (cfg.mom ?? {}) as Row;
        const names = Object.keys(mom);
        if (names.length === 0) return w.noMom;
        return `${listed(w.mom, names.map((n) => `- **${n}**`))}\n\n${w.momRun}`;
      }
      return w.momTerminal;
    }
    if (['profile', 'persona', 'soul', 'about'].includes(cmd.name)) {
      const { content } = (await call('persona.get', { key: cmd.name === 'about' ? 'about' : 'soul' })) as Row;
      return str(content) || w.nothingWritten;
    }
    if (cmd.name === 'env' && sub === 'set') {
      await call('env.set', { name: positionals[0], value: positionals[1] });
      return w.set(positionals[0] ?? '');
    }
    if (cmd.name in HANDLERS) return await HANDLERS[cmd.name](cmd.args);
    return w.unknown(`${cmd.name} ${sub}`.trim());
  } catch (e) {
    return w.failed(cmd.name, e instanceof Error ? e.message : String(e));
  }
}
