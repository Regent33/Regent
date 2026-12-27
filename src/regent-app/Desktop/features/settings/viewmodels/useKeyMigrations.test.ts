import { describe, expect, test } from 'bun:test';
import { parseMigrations } from './useKeyMigrations';

describe('parseMigrations', () => {
  test('reads the deacon list: names and reason only', () => {
    const rows = parseMigrations([
      { from: 'REGENT_API_KEY', to: 'GROQ_API_KEY', provider: 'groq', reason: 'move it' },
    ]);
    expect(rows).toEqual([
      { from: 'REGENT_API_KEY', to: 'GROQ_API_KEY', provider: 'groq', reason: 'move it' },
    ]);
  });

  test('ignores anything malformed, and an older deacon (no list) is no banner', () => {
    expect(parseMigrations(undefined)).toEqual([]);
    expect(parseMigrations({ from: 'A', to: 'B' })).toEqual([]);
    expect(parseMigrations([null, 3, { from: 'A' }, { to: 'B' }])).toEqual([]);
  });

  test('reads rebind (a shared key, Move repoints the provider); anything but true is false (W1)', () => {
    const rows = parseMigrations([
      { from: 'REGENT_API_KEY', to: 'GROQ_API_KEY', provider: 'groq', reason: 'r', rebind: true },
      { from: 'REGENT_API_KEY', to: 'MISTRAL_API_KEY', provider: 'mistral', reason: 'r', rebind: 'yes' },
      { from: 'REGENT_API_KEY', to: 'OPENAI_API_KEY', provider: 'openai', reason: 'r' },
    ]);
    expect(rows.map((row) => row.rebind === true)).toEqual([true, false, false]);
  });

  test('a missing provider stays missing (none is invented from the var); the reason is filled', () => {
    const [row] = parseMigrations([{ from: 'REGENT_API_KEY', to: 'GROQ_API_KEY' }]);
    expect(row?.provider).toBeUndefined();
    expect(row?.reason).toContain('REGENT_API_KEY');
  });
});
