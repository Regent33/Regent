// What the App makes of the engine's word about the gateway, and that a press
// asks for one thing at a time.
import { afterEach, expect, test } from 'bun:test';
import { gatewayLine, gatewayWhy } from '@/features/messaging/presentation/GatewayPanel';
import { restartGateway, setGatewayModel, setGatewayOn, toGateway } from './gateway';

const RUNNING = {
  state: 'running', pid: 4, apps: ['telegram', 'slack'], address: 'http://127.0.0.1:7878', trouble: null,
  at_login: true, model: null, answers_with: 'groq/llama',
};

const shell = globalThis as { window?: unknown };
const before = shell.window;
afterEach(() => {
  if (before === undefined) delete shell.window;
  else shell.window = before;
});

/** The engine, answering `body` to everything. */
function engine(body: unknown): [string, unknown][] {
  const asked: [string, unknown][] = [];
  const invoke = async (_: string, { method, params }: { method: string; params: unknown }) => {
    asked.push([method, params]);
    return { result: body };
  };
  shell.window = { __TAURI_INTERNALS__: { invoke } };
  return asked;
}

test('what the engine says is said in plain words', () => {
  const running = toGateway(RUNNING);
  expect(running).toMatchObject({ apps: ['telegram', 'slack'], atLogin: true, answersWith: 'groq/llama' });
  expect(running?.model).toBeUndefined();
  expect(gatewayLine({ gateway: running })).toContain('Telegram and Slack');
  expect(gatewayLine({ gateway: toGateway({ state: 'running', pid: 7 }) })).toBe('Messaging on');
  expect(gatewayLine({ gateway: running, busy: 'off' })).toBe('Stopping…');
  expect(gatewayLine({})).toContain('Looking');

  const refused = toGateway({ ...RUNNING, state: 'failed', apps: [], trouble: { code: 'refused', app: 'telegram', detail: 'Unauthorized (401)' } });
  expect(gatewayWhy(refused?.trouble)).toContain('Telegram refused the key');
  // A reason from a newer engine still gives a sentence.
  expect(gatewayWhy({ code: 'something_new', detail: '' })).toBe('It stopped by itself. Switch it on again.');
  // An older engine answers something else, or nothing.
  expect(toGateway(null)).toBeUndefined();
  expect(toGateway({ state: 'odd' })).toBeUndefined();
});

test('one change at a time, and a restart is off and on', async () => {
  const asked = engine(RUNNING);
  await Promise.all([setGatewayOn(true), setGatewayOn(false)]);
  expect(asked).toEqual([['gateway.set', { on: true }]]);
  asked.length = 0;
  await restartGateway();
  expect(asked).toEqual([['gateway.set', { on: false }], ['gateway.set', { on: true }]]);
  asked.length = 0;
  await setGatewayModel('groq/other');
  await setGatewayModel(undefined);
  expect(asked.filter(([method]) => method === 'config.set').map(([, params]) => params)).toEqual([
    { path: 'gateway.model', value: 'groq/other' },
    { path: 'gateway.model', value: null },
  ]);
});
