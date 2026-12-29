import { test, expect } from 'bun:test';
import { ok } from '@/shared/kernel/result';
import { signIn } from './mcpSignIn';

const login = { name: 'docs', revision: 'r' };
const url = 'https://accounts.example/oauth?state=test';

test('OAuth hands only the HTTPS request to the browser and polls the matching ticket', async () => {
  const calls: unknown[] = [];
  let opened = '';
  const result = await signIn(login, async (method, params) => {
    calls.push([method, params]);
    if (method === 'mcp.authorize') return ok({ name: 'docs', url, ticket: 'user-grant' });
    return ok(calls.length === 2 ? { name: 'docs', pending: true } : { name: 'docs', ok: true });
  }, undefined, async href => { opened = String(href); }, 0);
  expect(result.ok).toBe(true);
  expect(opened).toBe(url);
  expect(calls).toHaveLength(3);
  expect(calls[2]).toEqual(['mcp.finish', { ...login, ticket: 'user-grant' }]);
});

test('never opens unsafe or unrelated sign-in pages or redeems cancelled sign-ins', async () => {
  let opened = false;
  for (const challenge of [{ url: 'http://bad.example/?state=x' }, { url: 'file:///a' }, { name: 'other' }, { ticket: '' }]) {
    const result = await signIn(login, async () => ok({ url, ticket: 'a', name: 'docs', ...challenge }),
      undefined, async () => { opened = true; }, 0);
    expect(result.ok).toBe(false);
  }
  expect(opened).toBe(false);
  const controller = new AbortController();
  const cancelled = await signIn(login, async method => {
    expect(method).toBe('mcp.authorize');
    return ok({ name: 'docs', ticket: 'a', url });
  }, controller.signal, async () => controller.abort(), 0);
  expect(cancelled.ok).toBe(false);
});
