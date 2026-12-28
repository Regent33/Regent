// `/steer`, `/subgoal`, `/branch` and `/rollback`: words into a running turn or goal, a copy of
// this chat, and the files its last turn changed put back. The answer shows
// beside the chat, never in it. `/goal`, `/plan` and `/review` go to the engine
// as they are; `goalNote` says what the check between a goal's rounds found.
import { type Row, call, rows, str } from './commandRpc';
import { parseSlashCommand } from './localCommands';
import { t } from '@/shared/i18n/t';

export interface WorkContext {
  sessionId?: string;
  busy: boolean;
  /** Sends this as an ordinary message. */
  send(text: string): void;
}

const NAMES = ['steer', 'subgoal', 'branch', 'rollback'];
const list = (changes: Row[]) => {
  const words = t().commands.work.changes as Readonly<Record<string, string>>;
  return changes.map((f) => `  ${words[str(f.change)] ?? str(f.change)}  ${str(f.path)}`).join('\n');
};

/** What to show, or `''` when the words went on as a message. Undefined when
 *  `text` is none of these commands. */
export function workCommand(
  text: string,
  files: number,
  context: WorkContext,
  rpc = call,
): Promise<string> | undefined {
  const cmd = parseSlashCommand(text);
  if (cmd === undefined || !NAMES.includes(cmd.name)) return undefined;
  if (files > 0) return Promise.resolve(t().commands.work.withoutFiles(cmd.name));
  return run(cmd.name, cmd.args, context, rpc).catch(
    (error: unknown) => `/${cmd.name}: ${error instanceof Error ? error.message : String(error)}`,
  );
}

async function run(name: string, args: string, context: WorkContext, rpc: typeof call): Promise<string> {
  const { sessionId, busy, send } = context;
  const w = t().commands.work;
  const ask = async (method: string, extra: Row = {}) =>
    ((await rpc(method, { session_id: sessionId, ...extra })) ?? {}) as Row;

  if (name === 'steer') {
    if (args === '') return w.steerHow;
    // Nothing is running, or it ended while this was on its way: it still has
    // to be said.
    if (!busy || sessionId === undefined || (await ask('session.steer', { text: args })).heard !== true) {
      send(args);
      return '';
    }
    return w.steered(args);
  }

  if (sessionId === undefined) return w.nothingSaid;
  if (name === 'subgoal') {
    if (args === '') return w.subgoalHow;
    const heard = (await ask('session.steer', { text: args, goal: true })).heard === true;
    return heard ? w.subgoalAdded(args) : w.noGoal;
  }
  if (name === 'branch') {
    if (args !== '') return w.branchAlone;
    const title = str((await ask('session.branch')).title);
    return `${title ? w.branchedAs(title) : w.branched}${busy ? ` ${w.branchedBusy}` : ''}`;
  }

  if (busy) return w.busy;
  const apply = /^y(es)?$/i.test(args);
  if (args !== '' && !apply) return w.rollbackHow;
  const changes = rows((await ask(apply ? 'session.rollback' : 'session.files')).changes);
  if (changes.length === 0) return w.nothingChanged;
  return (apply ? w.putBack : w.lastChanged)(list(changes));
}

/** One line for a `goal.progress` event, and whether it needs the user. */
export function goalNote(event: Row): { text: string; tone: 'ok' | 'warn' } | undefined {
  const why = str(event.note);
  const w = t().commands.work;
  switch (event.state) {
    case 'going_on':
      return { text: `${w.goalRound(Number(event.turn), Number(event.of))} ${why}`, tone: 'ok' };
    case 'met':
      return { text: `${w.goalMet} ${why}`, tone: 'ok' };
    case 'needs_you':
      return { text: `${w.goalNeedsYou} ${why}`, tone: 'warn' };
    case 'out_of_turns':
      return { text: `${w.goalOutOfTurns(Number(event.of))} ${why}`, tone: 'warn' };
    default:
      return undefined;
  }
}
