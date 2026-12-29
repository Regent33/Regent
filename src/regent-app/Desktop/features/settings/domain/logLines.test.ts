import { expect, test } from 'bun:test';
import { logEntries, logLine } from './logLines';

test('a line says when, how bad, which part and what', () => {
  expect(logLine('2026-12-26T08:01:09.53+08:00 ERROR regent_tools::infra::shell: it broke: badly')).toEqual({
    time: '08:01:09', level: 'error', from: 'tools, shell', text: 'it broke: badly',
  });
  expect(logLine('2026-12-26T08:01:09.53+08:00  WARN regent_deacon: slow')).toMatchObject({ level: 'warn', from: 'deacon', text: 'slow' });
  // A module that is called "error" is no error.
  expect(logLine('2026-12-26T08:01:09.53+08:00  INFO regent_kernel::error: fine').level).toBe('info');
});

test('the voice server writes no times, so its words say how bad it is', () => {
  const lines = logEntries(['[turn] asr=0.98s', '[asr] NVIDIA did not respond in time', 'the engine failed']);
  expect(lines.map((l) => l.level)).toEqual(['info', 'warn', 'error']);
  expect(lines[0]).toEqual({ level: 'info', text: '[turn] asr=0.98s' });
});

test('the lines under an entry belong to it', () => {
  const entries = logEntries(['2026-12-26T08:01:09.5+08:00 ERROR regent_tools::shell: it broke', '  at line 4']);
  expect(entries).toHaveLength(1);
  expect(entries[0]?.text).toBe('it broke\n  at line 4');
});
