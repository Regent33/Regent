import { expect, test } from 'bun:test';
import { findTools, firstSentence, hasGroup, hasTool, others, toggled, toolLabel, TOOL_GROUPS } from './tools';

test('a group goes in and out as a whole, and the rest stays', () => {
  const some = toggled('my_tool', TOOL_GROUPS.pages, true);
  expect(some).toBe('my_tool,web_fetch');
  expect(hasGroup(some, 'pages')).toBe(true);
  expect(hasGroup(some, 'files')).toBe(false);
  expect(others(some)).toEqual(['my_tool']);
  expect(toggled(some, TOOL_GROUPS.pages, false)).toBe('my_tool');
  expect(toggled(null, ['a'], false)).toBe('');
});

test('half a group is shown by name, so nobody thinks it has all of it', () => {
  expect(hasGroup('read_file, ls', 'files')).toBe(false);
  expect(others('read_file, ls,web_search')).toEqual(['read_file', 'ls']);
});

test('a search finds a tool by its name first, then by what it does', () => {
  const tool = (name: string, about: string) => ({ name, about, off: false });
  const all = [tool('web_fetch', 'Read a page. Say "patch" never.'), tool('apply_patch', 'Change several files at once.'), tool('calc', 'Sums.')];
  expect(findTools(all, 'patch').map((x) => x.name)).toEqual(['apply_patch', 'web_fetch']);
  expect(findTools(all, 'Apply p').map((x) => x.name)).toEqual(['apply_patch']);
  expect(findTools(all, '')).toHaveLength(3);
  expect(findTools(all, 'nothing like it')).toEqual([]);
  expect(toolLabel('apply_patch')).toBe('Apply patch');
  expect(firstSentence('Read a page. Say "patch" never.')).toBe('Read a page.');
  expect(hasTool('calc, web_fetch', 'web_fetch')).toBe(true);
});
