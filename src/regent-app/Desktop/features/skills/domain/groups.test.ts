import { expect, test } from 'bun:test';
import { TOOL_GROUPS, found, grouping, inOrder, toolGroupOf } from './groups';
import { toolAbout } from '@/shared/i18n/en/toolAbout';
import { toolNames } from '@/shared/i18n/en/toolNames';

test('every tool with a sentence has a name of its own, and every group is used', () => {
  for (const tool of Object.keys(toolAbout)) expect(Object.keys(toolNames)).toContain(tool);
  const used = ['everyday', 'file', 'web', 'screen', 'media', 'memory', 'schedule', 'skills'].map(toolGroupOf);
  expect(used).toEqual([...TOOL_GROUPS]);
  expect(toolGroupOf('mcp-notion')).toBeUndefined();
  expect(toolGroupOf('constructor')).toBeUndefined();
});

test('a group needs two, and what stands alone shares the last one', () => {
  const group = grouping(['process', 'maps', 'process', undefined, 'code-review', 'code-review'], 'Other');
  expect(group('process')).toBe('Process');
  expect(group('code-review')).toBe('Code review');
  expect(group('maps')).toBe('Other');
  expect(group(undefined)).toBe('Other');
});

test('two spellings of one group are one group', () => {
  const group = grouping(['Code-Review', 'code review'], 'Other');
  expect(group('Code-Review')).toBe('Code review');
  expect(group('code review')).toBe('Code review');
});

test('a search looks at the start of words, and anywhere in Chinese and Japanese', () => {
  expect(found('github-pr-workflow', 'git')).toBe(true);
  expect(found('Random numbers and digits', 'git')).toBe(false);
  expect(found('Pull requests on GitHub', 'requests on')).toBe(true);
  expect(found('整理文件和表格', '文件')).toBe(true);
  expect(found('anything', '  ')).toBe(true);
});

test('the everyday group stands first and the programmers\' last', () => {
  expect(['Research', 'Programming', 'Everyday', 'Art'].sort(inOrder('Everyday', 'Programming'))).toEqual(['Everyday', 'Art', 'Research', 'Programming']);
});
