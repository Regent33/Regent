import { test, expect } from 'bun:test';
import { err, failure, ok } from '@/shared/kernel/result';
import { syncMcp } from './mcp';

const catalog = {
  servers: [{
    name: 'docs', revision: 'new-revision', transport: 'http', enabled: true, allow_chat: false, status: 'connected',
    tools: ['find'], allow_tools: [], url: 'https://example.org/mcp',
  }],
  presets: [],
};

test('reloading after connect reads tool discovery from the engine', async () => {
  const calls: unknown[] = [];
  const result = await syncMcp({ method: 'connect', params: { name: 'docs', revision: 'reviewed' } }, async (method, params) => {
    calls.push([method, params]);
    return ok(method === 'mcp.list' ? catalog : { name: 'docs', ok: true });
  });
  expect(calls).toEqual([['mcp.connect', { name: 'docs', revision: 'reviewed' }], ['mcp.list', {}]]);
  expect(result).toEqual(ok(catalog));
});

test('a rejected chat permission edit is not retried or treated as saved', async () => {
  const calls: unknown[] = [];
  const result = await syncMcp({ method: 'set', params: { name: 'docs', allow_chat: true } }, async (method, params) => {
    calls.push([method, params]);
    return err(failure('rpc', 'Owner permissions required'));
  });
  expect(calls).toEqual([['mcp.set', { name: 'docs', allow_chat: true }]]);
  expect(result).toMatchObject({ ok: false, error: { message: 'Owner permissions required' } });
});

test('a stale acknowledgement or invalid catalog cannot enable the controls', async () => {
  const removed = await syncMcp({ method: 'remove', params: { name: 'docs' } }, async () => ok({ name: 'wrong', ok: true }));
  expect(removed.ok).toBe(false);
  for (const reply of [null, {}, { servers: [{ name: 'docs' }], presets: [] }, { servers: [], presets: [null] }]) {
    expect((await syncMcp(undefined, async () => ok(reply))).ok).toBe(false);
  }
});

test('malformed server lists cannot control the wrong program or silently change tool scope', async () => {
  const docs = catalog.servers[0];
  const local = { ...docs, transport: 'stdio', command: '/opt/docs', url: null, args: ['--quiet'] };
  const read = (servers: unknown[]) => syncMcp(undefined, async () => ok({ servers, presets: [] }));
  expect((await read([local])).ok).toBe(true);
  for (const rows of [
    [docs, docs], [{ ...local, args: [1] }], [{ ...local, url: docs.url }],
    [{ ...docs, allow_tools: ['read,write'] }], [{ ...docs, tools: ['<script>'] }],
  ]) {
    expect((await read(rows)).ok).toBe(false);
  }
});

test('the desktop never degrades to a name-only connection if a revision is missing', async () => {
  for (const revision of [undefined, null, '', '   ', 1]) {
    const servers = [{ ...catalog.servers[0], revision }];
    const list = await syncMcp(undefined, async () => ok({ servers, presets: [] }));
    expect(list.ok).toBe(false);
  }
  let called = false;
  const result = await syncMcp({ method: 'connect', params: { name: 'docs', revision: '' } }, async () => {
    called = true;
    return ok({ name: 'docs', ok: true });
  });
  expect(result.ok).toBe(false);
  expect(called).toBe(false);
});

test('what the engine has to say about a connection reaches the page', async () => {
  const connect = { method: 'connect', params: { name: 'docs', revision: 'reviewed' } } as const;
  const said = (notes: unknown) => syncMcp(connect, async (method) =>
    ok(method === 'mcp.list' ? catalog : { name: 'docs', ok: true, notes }));
  const notes = ['"make.cube" was left out: models don\'t take a name like that.'];
  expect(await said(notes)).toEqual(ok({ ...catalog, notes }));
  for (const none of [[], undefined, 'text', [1]]) expect(await said(none)).toEqual(ok(catalog));
});
