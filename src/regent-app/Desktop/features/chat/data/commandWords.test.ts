import { expect, test } from 'bun:test';
import { en } from '@/shared/i18n/en';
import { whatItDoes } from './subCommands';

// The runner is Bun; the app's own types do not carry it (see bun-test.d.ts).
declare const Bun: { file(path: URL): { text(): Promise<string> } };

test('every command the engine lists has its words here, and no others do', async () => {
  const rust = await Bun.file(
    new URL('../../../../../crates/regent-deacon/src/application/dispatcher/catalog_data.rs', import.meta.url),
  ).text();
  const engine = [...rust.matchAll(/\{"name": "([a-z]+)",\s*"description"/g)].map((m) => m[1]);
  expect(engine.length).toBeGreaterThan(40);
  expect(Object.keys(en.commands.what).sort()).toEqual(engine.sort());
});

test('a command only a newer engine knows keeps the engine’s own words', () => {
  expect(whatItDoes('help', 'x')).toBe(en.commands.what.help);
  expect(whatItDoes('later', 'Something new')).toBe('Something new');
});
