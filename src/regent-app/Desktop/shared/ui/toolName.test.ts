import { expect, test } from 'bun:test';
import { toolName } from './toolName';

test('a step reads as words, also for a tool nobody named here', () => {
  expect(toolName('write_file')).toBe('Write');
  expect(toolName('find_sounds')).toBe('Find sounds');
  expect(toolName('mcp__linear__create_issue')).toBe('Linear: create issue');
  // Not a word every object has.
  expect(toolName('constructor')).toBe('Constructor');
});
