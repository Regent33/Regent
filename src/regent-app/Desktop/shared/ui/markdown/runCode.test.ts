import { expect, test } from 'bun:test';
import { commandsOf } from './runCode';

test('a block of commands can be run, whatever it is called', () => {
  expect(commandsOf('bash', 'git status\n\ngit log\n')).toBe('git status\n\ngit log');
  expect(commandsOf('powershell', 'Get-Date')).toBe('Get-Date');
  // Regent writes his own commands without a language.
  expect(commandsOf('', 'regent kanban remove a\nregent kanban remove b\n')).toBe('regent kanban remove a\nregent kanban remove b');
  expect(commandsOf('text', 'regent status')).toBe('regent status');
});

test('a pasted session gives its commands, not what came back', () => {
  expect(commandsOf('console', '$ ls\na.txt\n$ cat a.txt\nhello')).toBe('ls\ncat a.txt');
  expect(commandsOf('text', 'PS C:\\work> dir')).toBe('dir');
});

test('what is no command offers no run', () => {
  expect(commandsOf('python', 'print(1)')).toBeUndefined();
  expect(commandsOf('', 'regent is a word\nand this is prose')).toBeUndefined();
  expect(commandsOf('bash', '# only a remark')).toBeUndefined();
  expect(commandsOf('text', '')).toBeUndefined();
});
