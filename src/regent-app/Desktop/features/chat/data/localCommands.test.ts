// What a / command answers: words, never the engine's JSON.
import { afterEach, expect, test } from 'bun:test';
import { askedPage, close } from '@/shared/state/overlays';
import { listOf } from './commandRpc';
import { isLocalCommand, parseSlashCommand, runLocalCommand } from './localCommands';

const shell = globalThis as { window?: unknown };
const before = shell.window;
afterEach(() => {
  close();
  if (before === undefined) delete shell.window;
  else shell.window = before;
});

const answers: Record<string, unknown> = {
  'status.get': { model: 'openrouter/openai/gpt-6.1-terra', active_sessions: 2, browser: { hint: 'run npx' }, cron: { jobs: 3, enabled: 2 } },
  version: { version: '0.2.0' },
  'persona.get': { key: 'about', content: 'I bake on Sundays.' },
};
const ask = (name: string, args = '') => {
  shell.window = { __TAURI_INTERNALS__: { invoke: async (_c: string, { method }: { method: string }) => ({ result: answers[method] }) } };
  return runLocalCommand({ name, args });
};

test('status and about are words', async () => {
  const status = await ask('status');
  expect(status).toContain('Regent 0.2.0');
  expect(status).toContain('Scheduled tasks: 2');
  expect(status).not.toMatch(/[{}]|npx|_/);
  expect(await ask('about')).toBe('I bake on Sundays.');
});

test('a command with a page of its own in Settings opens it', async () => {
  for (const [name, page] of [['keys', 'apiKeys'], ['logs', 'logs'], ['config', 'advanced'], ['security', 'safety']]) {
    expect(isLocalCommand(name)).toBe(true);
    expect(await ask(name)).toMatch(/^Opened \*\*/);
    expect(askedPage()).toBe(page);
  }
});

test('a list leads with names and leaves out what is empty', () => {
  expect(listOf([{ id: 'a1', name: 'mine', kind: 'llamacpp', key: null, models: ['m1', 'm2'] }, 'plain'])).toBe(
    '- **mine**\n  - kind: llamacpp\n  - models\n    - m1\n    - m2\n- plain',
  );
  expect(listOf({ ok: true, more: {} })).toBe('- ok: true');
});

test('the board answers to both of its names', () => {
  expect(parseSlashCommand('/board create Milk')).toEqual({ name: 'kanban', args: 'create Milk' });
  expect(parseSlashCommand('/kanban')).toEqual({ name: 'kanban', args: '' });
});
