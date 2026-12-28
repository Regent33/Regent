import { expect, test } from 'bun:test';
import { renderToStaticMarkup } from 'react-dom/server';
import type { KeyMigrationsState } from '@/features/settings/viewmodels/useKeyMigrations';
import { KeyMigrationBanner } from './KeyMigrationBanner';

const groq = { from: 'REGENT_API_KEY', to: 'GROQ_API_KEY', provider: 'groq', reason: 'r1' };
const mistral = { from: 'REGENT_API_KEY', to: 'MISTRAL_API_KEY', provider: 'mistral', reason: 'r2' };
const vm = (patch: Partial<KeyMigrationsState> = {}): KeyMigrationsState => ({
  entries: [groq, mistral],
  move: () => {},
  ...patch,
});
// The key rows' labels, as Settings shows them (env.list).
const labels: Record<string, string> = {
  GROQ_API_KEY: 'Groq',
  MISTRAL_API_KEY: 'Mistral',
  OPENAI_API_KEY: 'OpenAI',
  GITHUB_TOKEN: 'GitHub Models',
  TAVILY_API_KEY: 'Tavily key',
  LEMONFOX_API_KEY: 'Lemonfox speech key',
};

test('search and speech labels, which end in "key", are not doubled (R1)', () => {
  const tavily = { from: 'REGENT_SEARCH_API_KEY', to: 'TAVILY_API_KEY', provider: 'tavily', reason: 'r' };
  const lemonfox = { from: 'REGENT_SPEECH_API_KEY', to: 'LEMONFOX_API_KEY', provider: 'lemonfox speech', reason: 'r' };
  const out = html(vm({ entries: [tavily, lemonfox] }));
  expect(out).toContain('Tavily has no key of its own');
  expect(out).toContain('Lemonfox speech has no key of its own');
  expect(out).not.toContain('key key');
  expect(out).not.toContain('speech speech');
});
const html = (state: KeyMigrationsState) =>
  renderToStaticMarkup(<KeyMigrationBanner vm={state} label={(name) => labels[name]} />);

test('nothing to move renders nothing', () => {
  expect(html(vm({ entries: [] }))).toBe('');
});

test('it is a labelled section that leads with the consequence', () => {
  const out = html(vm());
  expect(out).toContain('<section');
  expect(out).toContain('aria-label="Some providers have no key of their own"');
  expect(out).toContain(
    'Groq has no key of its own. If REGENT_API_KEY holds your Groq key, move it; if not, add a Groq key.',
  );
  expect(out).toContain('Mistral has no key of its own');
});

test('every Move button says which key goes where, so rows are told apart', () => {
  const out = html(vm());
  expect(out).toContain('aria-label="Move REGENT_API_KEY to GROQ_API_KEY for Groq"');
  expect(out).toContain('aria-label="Move REGENT_API_KEY to MISTRAL_API_KEY for Mistral"');
});

test('while moving, the button keeps its name, reports busy, and keeps its width', () => {
  const out = html(vm({ moving: 'REGENT_API_KEY>GROQ_API_KEY' }));
  expect(out).toContain('aria-busy="true"');
  expect(out).toContain('aria-label="Move REGENT_API_KEY to GROQ_API_KEY for Groq"');
  expect(out).toContain('min-w-');
});

test('an error is set in the primary text colour, with a danger glyph beside it', () => {
  const out = html(vm({ error: 'could not move the key' }));
  const alert = /<p role="alert" class="([^"]*)"/.exec(out)?.[1] ?? '';
  expect(alert).toContain('text-text-primary');
  expect(alert).not.toContain('text-danger');
  expect(out).toContain('text-danger'); // the glyph carries the colour
});

test('providers are named as Settings names them, not from their wire id (N6)', () => {
  const out = html(
    vm({
      entries: [
        { from: 'REGENT_API_KEY', to: 'OPENAI_API_KEY', provider: 'openai', reason: 'r' },
        { from: 'REGENT_API_KEY', to: 'GITHUB_TOKEN', provider: 'github-models', reason: 'r' },
      ],
    }),
  );
  expect(out).toContain('OpenAI has no key of its own');
  expect(out).toContain('GitHub Models has no key of its own');
  expect(out).not.toContain('Openai');
  expect(out).not.toContain('Github-models');
});

test('with no provider named, the variable is named plainly', () => {
  const entry = { from: 'REGENT_API_KEY', to: 'GROQ_API_KEY', reason: 'r' };
  const out = html(vm({ entries: [entry] }));
  expect(out).toContain('No key is set in GROQ_API_KEY, so those calls fail.');
  expect(out).toContain('aria-label="Move REGENT_API_KEY to GROQ_API_KEY"');
  expect(out).not.toContain('Groq has');
});

test('a shared-key row says to press Move after setting the key; other rows do not (W1)', () => {
  const out = html(vm({ entries: [{ ...groq, rebind: true }, mistral] }));
  expect(out).toContain(
    'If REGENT_API_KEY holds your Groq key, move it; if not, add a Groq key, then press Move to point Groq at it.',
  );
  expect(out).toContain('if not, add a Mistral key.');
  expect(out).not.toContain('point Mistral at it');
});

test('the model row and the speech row of one provider differ in text and in name (B3)', () => {
  const out = html(
    vm({
      entries: [
        { from: 'REGENT_API_KEY', to: 'OPENAI_API_KEY', provider: 'openai', reason: 'r' },
        { from: 'REGENT_API_KEY', to: 'OPENAI_API_KEY', provider: 'openai speech', reason: 'r' },
      ],
    }),
  );
  expect(out).toContain('OpenAI has no key of its own.');
  expect(out).toContain('OpenAI speech has no key of its own.');
  expect(out).toContain('aria-label="Move REGENT_API_KEY to OPENAI_API_KEY for OpenAI"');
  expect(out).toContain('aria-label="Move REGENT_API_KEY to OPENAI_API_KEY for OpenAI speech"');
});
