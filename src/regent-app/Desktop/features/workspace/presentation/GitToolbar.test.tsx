import { expect, test } from 'bun:test';
import { renderToStaticMarkup } from 'react-dom/server';
import type { GitStatus } from '@/features/workspace/domain/workspaceModel';
import { FileTree } from './FileTree';
import { GitToolbar } from './GitToolbar';

const STATUS: GitStatus = {
  isRepo: true, branch: 'main', ahead: 0, behind: 0, dirty: true, prefix: '',
  entries: [{ path: 'a.ts', status: ' M', staged: false }],
};
const bar = (working: boolean) => renderToStaticMarkup(
  <GitToolbar status={STATUS} busy={false} working={working} onClearError={() => {}} onCommit={async () => true} onPush={async () => true} onShowChanges={() => {}} />,
);

// It was grey for as long as he worked, and nothing said why.
test('a commit message can be written while Regent works, and it says what goes in', () => {
  const input = bar(true).match(/<input[^>]*>/)?.[0] ?? '';
  expect(input).not.toContain('disabled');
  expect(input).not.toContain('readOnly');
  expect(bar(true)).toContain('Regent is still working');
  expect(bar(false)).not.toContain('Regent is still working');
});

test('the file list says what git says', () => {
  const page = renderToStaticMarkup(
    <FileTree
      levels={{ '': [{ name: 'src', path: 'src', isDir: true }, { name: 'a.ts', path: 'a.ts', isDir: false }, { name: 'b.ts', path: 'b.ts', isDir: false }] }}
      expanded={new Set()}
      marks={new Map([['a.ts', 'new'], ['src', 'changed']])}
      onToggle={() => {}} onOpen={() => {}} onSelect={() => {}}
    />,
  );
  expect(page.match(/role="img" aria-label="[^"]+"/g)).toEqual(['role="img" aria-label="Changed"', 'role="img" aria-label="New"']);
});

test('a commit says which open file it will not have', () => {
  const page = renderToStaticMarkup(
    <GitToolbar status={STATUS} busy={false} working={false} unsaved="a.ts" onClearError={() => {}} onCommit={async () => true} onPush={async () => true} onShowChanges={() => {}} />,
  );
  expect(page).toContain('a.ts has changes you haven’t saved');
  expect(bar(false)).not.toContain('saved');
});
