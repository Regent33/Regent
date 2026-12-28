import { expect, test } from 'bun:test';
import { renderToStaticMarkup } from 'react-dom/server';
import type { OldChat } from '@/features/settings/domain/chatImport';
import type { ChatImport } from '@/features/settings/viewmodels/useChatImport';
import { ImportChatsPanel } from './ImportChats';

const chat = (id: string, state: OldChat['state'], project?: string): OldChat => ({
  id, title: `Title ${id}`, usedAt: Date.UTC(2026, 11, 3), state, ...(project !== undefined && { project }),
});
const noop = () => {};
const html = (patch: Partial<ChatImport> = {}) =>
  renderToStaticMarkup(
    <ImportChatsPanel
      vm={{
        step: 'closed', tool: 'claude-code', listing: { chats: [], leftOut: [], undo: 0 }, progress: { done: 0, total: 0 },
        look: noop, copy: noop, undo: noop, close: noop, ...patch,
      }}
    />,
  );

test('closed, it is one row that says what happens to the files', () => {
  const out = html();
  expect(out).toContain('Old chats');
  expect(out).toContain('only read');
  expect(out).toContain('Claude Code');
  expect(out).toContain('Codex');
  expect(out).not.toContain('checkbox');
});

test('choosing starts with nothing ticked and nothing to copy', () => {
  const chats = [chat('a', 'new', 'D:\\work\\site'), chat('b', 'copied', 'D:\\work\\site'), chat('c', 'new')];
  const out = html({ step: 'choosing', listing: { chats, leftOut: [{ file: 'bad.jsonl', why: 'it is damaged' }], undo: 0 } });
  expect(out).toContain('Everything not in Regent yet');
  expect(out).toContain('1 of 2 chats new');
  expect(out).toContain('No folder');
  expect(out).not.toMatch(/type="checkbox"[^>]*checked/);
  expect(out).toMatch(/disabled=""[^>]*>Copy</);
  expect(out).toContain('bad.jsonl: it is damaged');
  expect(out).not.toContain('Take it back');
});

test('an import that can be taken back says so', () => {
  const out = html({ step: 'choosing', listing: { chats: [chat('a', 'copied')], leftOut: [], undo: 42 } });
  expect(out).toContain('Your last import brought 42 chats.');
  expect(out).toContain('Take it back');
  expect(out).toContain('All of them are in Regent already.');
});

test('while copying it says how far it is, and no second one can start', () => {
  const out = html({ step: 'copying', progress: { done: 30, total: 120 } });
  expect(out).toContain('Copying 30 of 120');
  expect(out).toContain('aria-valuenow="25"');
  expect(out.match(/disabled=""/g)).toHaveLength(2);
});

test('the result names what was left out, and why', () => {
  const leftOut = Array.from({ length: 7 }, (_, n) => ({ file: `f${n}.jsonl`, why: 'it is damaged' }));
  const out = html({ step: 'copied', report: { added: 40, updated: 2, leftOut } });
  expect(out).toContain('40 chats copied');
  expect(out).toContain('2 chats had grown');
  expect(out).toContain('7 files were left out');
  expect(out).toContain('f4.jsonl: it is damaged');
  expect(out).not.toContain('f5.jsonl');
  expect(out).toContain('and 2 more');
});

test('no chats and an error are said in words', () => {
  expect(html({ step: 'choosing', tool: 'codex' })).toContain('No Codex chats on this computer.');
  expect(html({ error: 'an import is still running' })).toContain('role="alert"');
});
