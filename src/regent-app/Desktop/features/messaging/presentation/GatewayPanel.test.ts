import { expect, test } from 'bun:test';
import { gatewayBrief } from './GatewayPanel';

const said = (code: string, app?: string) => gatewayBrief({ code, app, detail: '' });

test('the status bar says what is wrong, not that something is', () => {
  expect(said('refused', 'telegram')).toBe('Telegram needs a new key');
  expect(said('busy', 'telegram')).toBe('Telegram is in use elsewhere');
  expect(said('address')).toBe('Another program blocks messaging');
  expect(said('anything new')).toBe('Messaging stopped by itself');
});

test('no app set up yet is no trouble', () => {
  expect(said('nothing_set_up')).toBeUndefined();
  expect(gatewayBrief(undefined)).toBeUndefined();
});
