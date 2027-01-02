// What a coding session of this chat does, told in the chat itself: its steps
// with the code they write, what it asks, and how its tests went. It works in a
// session of its own, which says so with `code.started`.
import { t } from '@/shared/i18n/t';
import type { ChatEvent } from '@/shared/kernel/transcript';
import { type DeaconEvent, subscribe } from '@/shared/state/deaconBus';
import { isInner } from '@/shared/ui/toolName';
import { askedFrom, clip, codeFromArgs, detailFromResult, detailFromStart } from './eventDetails';

const METHODS = ['code.planning', 'code.started', 'code.checking', 'code.verify', 'code.reverted'] as const;

/** Where the following stands, for whoever goes on with it. */
export interface CodeWork {
  /** This chat's `code_task` runs: only then are `code.*` events its own. */
  readonly active: boolean;
  readonly sessions: readonly string[];
}

export interface CodeFlow {
  begin(): void;
  end(): void;
  leave(): CodeWork;
}

/** One event of the coding session. Its words stay out: its report comes as the
 * result of `code_task`. */
function step(event: DeaconEvent, dispatch: (event: ChatEvent) => void, session: string): void {
  const p = event.params;
  const tool = typeof p.tool === 'string' ? p.tool : undefined;
  if (event.method === 'tool.start' && tool !== undefined && !isInner(tool)) {
    dispatch({ type: 'tool-start', name: tool, detail: detailFromStart(p), code: codeFromArgs(p.args_detail) });
  } else if (event.method === 'tool.complete' && tool !== undefined) {
    dispatch({ type: 'tool-end', name: tool, isError: p.is_error === true, ...detailFromResult(p.result_summary) });
  } else if (event.method === 'turn.complete' && typeof p.error === 'string' && p.error !== '') {
    dispatch({ type: 'notice', text: clip(p.error, 200), tone: 'warn' });
  } else {
    // It asked, nobody saw it, and two minutes later that was no answer
    // (found 2026-12-30).
    const asked = askedFrom(event, session);
    if (asked !== undefined) dispatch(asked);
  }
}

export function followCode(
  dispatch: (event: ChatEvent) => void,
  before?: CodeWork,
  listen: typeof subscribe = subscribe,
): CodeFlow {
  let active = before?.active ?? false;
  const sessions = new Map<string, () => void>();
  const follow = (id: string) => {
    if (!sessions.has(id)) sessions.set(id, listen({ sessionId: id }, (event) => step(event, dispatch, id)));
  };
  const about = ({ method, params: p }: DeaconEvent) => {
    if (!active) return;
    const s = t().chat.transcript;
    if (method === 'code.verify') {
      const passed = p.passed === true;
      const why = typeof p.summary === 'string' && p.summary !== '' ? `: ${p.summary}` : '';
      dispatch({ type: 'notice', text: `${passed ? s.verifyPassed : s.verifyFailed}${why}`, tone: passed ? 'ok' : 'warn' });
    } else if (method === 'code.reverted') {
      dispatch({ type: 'notice', text: s.codeReverted, tone: 'warn' });
    } else if (typeof p.session_id === 'string') {
      const text = { 'code.planning': s.codePlanning, 'code.checking': s.codeChecking }[method] ?? s.codeExecuting;
      dispatch({ type: 'notice', text, tone: 'ok' });
      follow(p.session_id);
    }
  };
  const offs = METHODS.map((method) => listen({ method }, about));
  before?.sessions.forEach(follow);
  const quiet = () => sessions.forEach((off) => off());
  return {
    begin: () => {
      active = true;
    },
    end: () => {
      active = false;
      quiet();
      sessions.clear();
    },
    leave: () => {
      quiet();
      offs.forEach((off) => off());
      return { active, sessions: [...sessions.keys()] };
    },
  };
}
