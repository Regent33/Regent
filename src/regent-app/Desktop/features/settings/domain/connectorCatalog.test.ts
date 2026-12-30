import { expect, test } from 'bun:test';
import type { McpCatalog, McpPreset, McpServer } from './mcp';
import { countConnectors, findServers } from './connectorCatalog';

const server = (name: string, tools: string[] = []): McpServer => ({
  name, tools, revision: 'v-1', transport: 'http', url: 'https://example.org/mcp', status: 'connected',
  enabled: true, allow_tools: [], allow_chat: false,
});
const preset = (id: string, label: string): McpPreset => ({ id, label, status: 'available', docs: 'https://example.org' });
const catalog: McpCatalog = {
  servers: [server('atlassian'), server('my-notes', ['find_page'])],
  presets: [preset('atlassian', 'Atlassian'), preset('stripe', 'Stripe')],
};
const names = (query: string) => findServers(catalog, query).map((s) => s.name);

test('a saved server is found by its name, its product and its tools', () => {
  expect(names('')).toEqual(['atlassian', 'my-notes']);
  expect(names(' NOTES ')).toEqual(['my-notes']);
  expect(names('jira')).toEqual(['atlassian']);
  expect(names('find_page')).toEqual(['my-notes']);
  expect(names('stripe')).toEqual([]);
});

test('a product that is also a saved server is counted once', () => {
  expect(countConnectors(catalog, '')).toBe(3);
  expect(countConnectors(catalog, 'jira')).toBe(1);
  expect(countConnectors(catalog, 'notes')).toBe(1);
  expect(countConnectors(catalog, 'nothing like it')).toBe(0);
  expect(countConnectors(undefined, '')).toBe(0);
});
