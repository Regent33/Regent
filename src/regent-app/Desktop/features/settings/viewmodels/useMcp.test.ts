import { expect, test } from 'bun:test';
import type { McpCatalog, McpServer } from '../domain/mcp';
import { mcpPrompt } from './useMcp';

const server: McpServer = {
  name: 'docs', revision: 'v-1', transport: 'stdio', command: '/opt/docs', args: ['--dir', 'a b'],
  enabled: false, status: 'disconnected', tools: [], allow_tools: ['read'], allow_chat: true,
};
const catalog: McpCatalog = { servers: [server], presets: [] };
const name = server.name;

test('connecting names the program, arguments, access and chat permissions before execution', () => {
  const prompt = mcpPrompt({ method: 'connect', params: { name, revision: server.revision } }, catalog);
  expect(prompt?.title).toContain('docs');
  expect(prompt?.description).toContain('with your permissions');
  expect(prompt?.description).toContain('["/opt/docs","--dir","a b"]');
  expect(prompt?.description).toContain('read');
  expect(prompt?.description).toContain('Your messaging apps can');
});

test('an unavailable or unsafe target blocks connection but still permits removal', () => {
  const change = { method: 'connect', params: { name, revision: server.revision } } as const;
  expect(mcpPrompt(change, { servers: [], presets: [] })).toBeUndefined();
  const unsafe = { ...catalog, servers: [{ ...server, args: ['--password'] }] };
  expect(mcpPrompt(change, unsafe)).toBeUndefined();
  expect(mcpPrompt({ method: 'remove', params: { name } }, unsafe)?.title).toContain('docs');
});

test('clearing the allowlist and granting external chat access have explicit, separate warnings', () => {
  const tools = mcpPrompt({ method: 'set', params: { name, allow_tools: [] } }, catalog);
  expect(tools?.description).toContain('all of its tools');
  const chat = mcpPrompt({ method: 'set', params: { name, allow_chat: true } }, catalog);
  expect(chat?.description).toContain('your data');
});

test('adding a server keeps it disconnected until separately confirmed', () => {
  const params = { name: 'new', url: 'https://docs.example.org', allow_tools: [], allow_chat: false as const };
  const prompt = mcpPrompt({ method: 'add', params }, catalog);
  expect(prompt?.description).toContain(params.url);
  expect(prompt?.description).toContain('Nothing is connected yet');
});

test('a stale row cannot request confirmation against a different revision of the same name', () => {
  const stale = { method: 'connect', params: { name, revision: 'old' } } as const;
  expect(mcpPrompt(stale, catalog)).toBeUndefined();
});

test('credential confirmation shows only the reviewed target and never the key', () => {
  const server = { name: 'obsidian', revision: 'rev', url: 'http://127.0.0.1:3001/mcp', transport: 'http' as const,
    enabled: false, status: 'disconnected', allow_tools: [], allow_chat: false, tools: [] };
  const params = { name: server.name, revision: server.revision, credential: { token: 'private-test-value' } };
  const catalog = { servers: [server], presets: [], vault: true };
  const prompt = mcpPrompt({ method: 'credential', params }, catalog);
  expect(prompt?.description).toContain(server.url);
  expect(JSON.stringify(prompt)).not.toContain(params.credential.token);
  expect(mcpPrompt({ method: 'credential', params: { ...params, revision: 'stale' } }, catalog)).toBeUndefined();
});

test('editing shows the replacement and refuses a stale review', () => {
  const catalog = { servers: [server], presets: [], editable: true };
  const params = { name: server.name, new_name: 'work', revision: server.revision,
    allow_tools: ['search'], url: 'https://example.org/mcp' };
  const prompt = mcpPrompt({ method: 'edit', params }, catalog);
  expect(prompt?.description).toContain(params.url);
  expect(prompt?.description).toContain('disconnects');
  expect(mcpPrompt({ method: 'edit', params: { ...params, revision: 'stale' } }, catalog)).toBeUndefined();
});
