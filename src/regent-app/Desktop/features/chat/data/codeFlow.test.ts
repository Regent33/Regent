import { t } from '@/shared/i18n/t';
import { expect, test } from 'bun:test';
import type { ChatEvent } from '@/shared/kernel/transcript';
import type { DeaconEvent, subscribe } from '@/shared/state/deaconBus';
import { followCode } from './codeFlow';

/** A bus that knows whose event it is, as the real one does. */
function bus() {
  const all = new Set<{ of: { sessionId?: string; method?: string }; tell: (event: DeaconEvent) => void }>();
  const listen = ((of: { sessionId?: string; method?: string }, tell: (event: DeaconEvent) => void) => {
    const one = { of, tell };
    all.add(one);
    return () => void all.delete(one);
  }) as typeof subscribe;
  const say = (method: string, params: Record<string, unknown> = {}) => {
    for (const { of, tell } of [...all]) {
      if ((of.method ?? method) === method && (of.sessionId ?? params.session_id) === params.session_id) tell({ method, params });
    }
  };
  return { all, listen, say };
}

test('a coding session is followed only while this chat has one', () => {
  const { all, listen, say } = bus();
  const seen: ChatEvent[] = [];
  const code = followCode((event) => seen.push(event), undefined, listen);
  say('code.started', { session_id: 'other' });
  expect(seen).toEqual([]);
  code.begin();
  say('code.started', { session_id: 'mine' });
  say('tool.start', { session_id: 'mine', tool: 'apply_patch', args_detail: { kind: 'patch', patch: '*** Update File: src/a.ts\n+x' } });
  say('tool.start', { session_id: 'other', tool: 'terminal' });
  expect(seen.map((event) => event.type)).toEqual(['notice', 'tool-start']);
  expect(seen[1]).toMatchObject({ detail: 'src/a.ts', code: { kind: 'patch' } });
  say('code.checking', { session_id: 'tester' });
  say('tool.start', { session_id: 'tester', tool: 'try_page' });
  expect(seen.slice(2)).toMatchObject([{ type: 'notice', text: t().chat.transcript.codeChecking }, { name: 'try_page' }]);
  code.end();
  say('tool.start', { session_id: 'mine', tool: 'terminal' });
  expect(seen.length).toBe(4);
  code.leave();
  expect(all.size).toBe(0);
});

// Nobody saw it, and two minutes later that counted as no answer.
test('what it asks comes to the chat, with whose question it is', () => {
  const { listen, say } = bus();
  const seen: ChatEvent[] = [];
  followCode((event) => seen.push(event), { active: true, sessions: ['mine'] }, listen);
  say('approval.request', { session_id: 'mine', tool: 'terminal', action: 'git push', reason: 'it leaves', card: 'c1' });
  say('question.request', { session_id: 'mine', questionnaire: { id: 'q', questions: [] } });
  expect(seen).toEqual([
    { type: 'approval', tool: 'terminal', action: 'git push', reason: 'it leaves', card: 'c1', session: 'mine' },
    { type: 'question', questionnaire: { id: 'q', questions: [] } as never, session: 'mine' },
  ]);
});
