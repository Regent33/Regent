// `/context`, `/usage` and `/insights` as the engine's numbers become tables.
import { afterEach, expect, test } from 'bun:test';
import { setActiveSession } from '@/shared/state/activeSession';
import { isLocalCommand, runLocalCommand } from './localCommands';

const shell = globalThis as { window?: unknown };
const before = shell.window;
afterEach(() => {
  setActiveSession(undefined);
  if (before === undefined) delete shell.window;
  else shell.window = before;
});

const asked: unknown[] = [];
function ask(name: string, result: unknown): Promise<string> {
  const invoke = async (_command: string, { method, params }: { method: string; params: unknown }) => {
    asked.push([method, params]);
    return { result };
  };
  shell.window = { __TAURI_INTERNALS__: { invoke } };
  return runLocalCommand({ name, args: '' });
}
const sum = (name: string, priced: number, cost: number) => ({ name, calls: 2, input: 10_000, cached: 9_000, output: 500, priced, cost });

test('context says how full the chat is and with what, the biggest first', async () => {
  expect(isLocalCommand('context') && isLocalCommand('usage')).toBe(true);
  expect(await ask('context', {})).toBe('Nothing sent yet, so nothing is filled.');
  setActiveSession('s1');
  const tools = Array.from({ length: 11 }, () => ({ name: 'find_sounds', est_tokens: 100 }));
  const parts = { instructions: 7_000, tools: 12_000, results: 30_000, you: 1_000, memory: 0 };
  const said = await ask('context', { used: 50_000, max: 200_000, compact_at: 160_000, parts, tools });
  expect(asked.at(-1)).toEqual(['context.budget', { session_id: 's1' }]);
  expect(said).toContain('This chat fills **50K** of 200K tokens (25%).');
  expect(said).toContain('| What tools gave back | 30K | 15% |\n| Tools he can use | 12K | 6% |');
  expect(said).toContain('| Your messages | 1K | 1% |\n| Free | 150K | 75% |');
  expect(said).not.toContain('Memory');
  expect(said).toContain('| **Biggest tools** |  |  |\n| Find sounds | 100 | <1% |');
  expect(said).toContain('| 3 other tools | 300 | <1% |');
  expect(said).toContain('At 160K Regent shortens');
});

test('while an answer runs only the instructions are known', async () => {
  setActiveSession('s1');
  const said = await ask('context', { parts: { instructions: 7_000 }, tool_defs: null });
  expect(said).toContain('| Regent’s instructions | 7K |');
  expect(said).toContain('once the answer is done');
  expect(said).not.toContain('Free');
});

test('usage sets this chat beside today and the week, with the price as far as it is known', async () => {
  setActiveSession('s1');
  const plan = sum('gpt-6.1-terra', 2, 0);
  const said = await ask('usage', {
    chat: { models: [plan], ever: { input: 60_000, output: 1 } },
    today: { models: [plan] },
    week: { models: [plan, sum('z-ai/glm-5.3', 2, 0.05), sum('nvidia/glm-5.3', 0, 0)], kinds: [sum('deacon', 2, 0.0004), sum('telegram', 1, 0.2)], days: [] },
    plan: true,
  });
  expect(said).toContain('| This chat | 2 | 10K | 90% | 500 | $0 |');
  expect(said).toContain('| Last 7 days | 6 | 30K | 90% | 1.5K | $0.05+ |');
  expect(said).toContain('| GPT-6.1 Terra |');
  expect(said).toContain('| z-ai/glm-5.3 | 2 | 10K | 90% | 500 | $0.05 |\n| nvidia/glm-5.3 | 2 | 10K | 90% | 500 | not told |');
  expect(said).toContain('$0: a free model');
  expect(said).toContain('| Chats | 2 | 10K | 90% | 500 | $0.0004 |\n| Telegram | 2 |');
  expect(said).toContain('read 50K more before');
  expect(said).toContain('(https://chatgpt.com/settings/usage)');
  expect(said).not.toContain('By day');
});

test('insights say where it went, and a title can’t break the table', async () => {
  const row = (name: string) => ({ name, sessions: 2, input: 4_500, output: 500 });
  const said = await ask('insights', {
    sessions: 3, turns: 10, turns_ok: 9, api_calls: 40, messages: 80, input_tokens: 9_000, output_tokens: 1_000,
    kinds: [row('code')], models: [row('')], chats: [row('a | [b](c)')], tools: [{ name: 'write_file', calls: 12 }],
  });
  expect(said).toContain('| Questions | 10 (1 went wrong) |');
  expect(said).toContain('| Coding | 2 | 4.5K | 500 | 50% |');
  expect(said).toContain('| not noted | 2 |');
  expect(said).toContain('| a \\| \\[b\\](c) | 2 |');
  expect(said).toContain('| Write | 12 |');
  // From an engine that only has the sums.
  expect(await ask('insights', { input_tokens: 3_600 })).toContain(`| Tokens read | ${(3600).toLocaleString()} |`);
});

test('compact says how much shorter the chat got, or that there is nothing to shorten', async () => {
  expect(await ask('compact', {})).toBe('Nothing sent yet, so nothing is filled.');
  setActiveSession('s1');
  expect(await ask('compact', { compacted: false })).toBe('There is nothing old enough to shorten yet.');
  expect(asked.at(-1)).toEqual(['session.compact', { session_id: 's1' }]);
  const said = await ask('compact', { compacted: true, before: 317_200, after: 58_300 });
  expect(said).toBe('Shortened from 317.2K to 58.3K tokens. All of it stays in the chat.');
});
