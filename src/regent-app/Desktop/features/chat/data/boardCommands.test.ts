import { expect, test } from 'bun:test';
import { runLocalCommand } from './localCommands';

// `/kanban archive` in a chat; the Board page has buttons for it.
test('a card goes into the archive from a chat, and back', async () => {
  const shell = globalThis as { window?: unknown };
  const before = shell.window;
  const asked: unknown[] = [];
  let ok = true;
  const invoke = async (_: string, { method, params }: { method: string; params: unknown }) => {
    asked.push([method, params]);
    return { result: { ok } };
  };
  shell.window = { __TAURI_INTERNALS__: { invoke } };
  try {
    expect(await runLocalCommand({ name: 'kanban', args: 'archive task_1' })).toBe('Task `task_1` → **Archived**.');
    expect(await runLocalCommand({ name: 'kanban', args: 'unarchive task_1' })).toBe('Task `task_1` → **Board**.');
    expect(asked).toEqual([
      ['kanban.archive', { id: 'task_1' }],
      ['kanban.unarchive', { id: 'task_1' }],
    ]);
    ok = false;
    expect(await runLocalCommand({ name: 'kanban', args: 'archive task_1' })).not.toContain('Archived');
  } finally {
    if (before === undefined) delete shell.window;
    else shell.window = before;
  }
});
