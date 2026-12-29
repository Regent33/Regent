import { expect, test } from 'bun:test';
import { readFileSync, readdirSync } from 'node:fs';
import { NotRegentsVoice, voiceToken } from './token';

const answers = (said: string) => {
  const asked: string[] = [];
  const fetcher = (async (url: string) => {
    asked.push(url);
    return new Response(said);
  }) as unknown as typeof fetch;
  return { asked, fetcher };
};

test('the shell judges the answer to a new question each time', async () => {
  const { asked, fetcher } = answers('its proof');
  const told: string[][] = [];
  const shell = async (...what: string[]) => { told.push(what); return 'token'; };
  expect(await voiceToken(shell, fetcher)).toBe('token');
  expect(await voiceToken(shell, fetcher)).toBe('token');
  const [first, second] = told;
  expect(first![0]).toBe('127.0.0.1:8000');
  expect(first![1]).toMatch(/^[0-9a-f]{32}$/);
  expect(first![2]).toBe('its proof');
  expect(second![1]).not.toBe(first![1]);
  expect(asked[0]).toBe(`http://127.0.0.1:8000/prove?nonce=${first![1]}`);
});

test('a program that only holds the port gets nothing and is named', async () => {
  const { fetcher } = answers('{"engine":"regent-voice-server (rust)"}');
  const refuses = () => Promise.reject('voice-not-proven');
  const why = (ask: () => Promise<string>) => voiceToken(ask, fetcher).catch((cause: unknown) => cause);
  expect((await why(refuses)) instanceof NotRegentsVoice).toBe(true);
  // A server that isn't up yet is another matter.
  const early = () => Promise.reject('the voice server has not started yet');
  expect(await why(early)).toBe('the voice server has not started yet');
});

// One way to the token: a second one would skip the proof.
test('nothing else in the App asks the shell for the token', () => {
  const askers = ['app', 'features', 'shared']
    .flatMap((folder) => (readdirSync(folder, { recursive: true }) as string[]).map((file) => `${folder}/${file.replaceAll('\\', '/')}`))
    .filter((file) => /\.tsx?$/.test(file) && !/\.test\.tsx?$/.test(file))
    .filter((file) => readFileSync(file, 'utf8').includes('voice_call_token'));
  expect(askers).toEqual(['shared/infrastructure/voice/token.ts']);
});
