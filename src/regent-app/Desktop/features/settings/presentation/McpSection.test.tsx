import { expect, test } from 'bun:test';
import { renderToStaticMarkup } from 'react-dom/server';
import type { McpServer } from '../domain/mcp';
import type { McpState } from '../viewmodels/useMcp';
import { McpPanel, McpSection } from './McpSection';

const server: McpServer = {
  name: 'docs', revision: 'v-1', transport: 'http', url: 'https://example.org/mcp', status: 'connected',
  enabled: true, tools: ['read', 'find'], allow_tools: ['read'], allow_chat: false,
};

function html(patch: Partial<McpState> = {}) {
  const vm: McpState = {
    catalog: { servers: [server], presets: [] }, busy: false, edit: () => {}, addCustom: () => {},
    refresh: () => {}, request: () => {}, confirm: () => {}, cancel: () => {}, ...patch,
  };
  return renderToStaticMarkup(<McpPanel vm={vm} />);
}

test('MCP distinguishes fetching or unavailable engine information from an empty list', () => {
  const page = renderToStaticMarkup(<McpSection />);
  expect(page).toContain('Each connector is an MCP server');
  expect(page).toContain('role="status"');
  expect(page).not.toContain('None yet');
  const error = html({ catalog: undefined, error: 'Engine unavailable' });
  expect(error).toContain('Engine unavailable');
  expect(error).toContain('Refresh');
  expect(error).not.toContain('Add your own');
  expect(html({ catalog: { servers: [], presets: [] } })).toContain('None yet');
});

test('presets with pending authorization or unavailable endpoints have no add or connect action', () => {
  const presets = ['authorization_required', 'coming_later', 'available'].map((status, index) => ({
    id: 'preset-' + index, label: 'Preset ' + index, status, docs: 'https://example.org',
    url: 'https://example.org/' + index,
  }));
  const page = html({ catalog: { servers: [], presets } });
  expect(page).toContain('Authorization required');
  expect(page).toContain('Coming later');
  expect(page).toContain('Preset 2');
  expect(page.match(/>Add</g)).toHaveLength(1);
  expect(page).not.toContain('>Connect<');
});

test('each server has its own status, tool names, permissions and connection controls', () => {
  const local = { ...server, name: 'local', enabled: false, status: 'disconnected', allow_chat: true };
  const page = html({ catalog: { servers: [server, local], presets: [] } });
  for (const text of ['Connected', 'Disconnected', '2 tools', 'find', 'Disconnect', 'Connect', 'Remove',
    '1 of 2 on', 'Allow on chat platforms']) expect(page).toContain(text);
  expect(page.match(/role="switch"/g)).toHaveLength(2);
  expect(page).toContain('aria-label="Disconnect docs"');
  expect(page).toContain('aria-label="Connect local"');
  expect(page).toContain('aria-label="Remove local"');
  expect(page).toContain('aria-label="Tools Regent may use (docs)"');
});

// The owner had to look up the exact names and type them (2026-12-29).
test('the tools of a connector are a list to tick, with what each one does', () => {
  const tool_list = [
    { name: 'read', about: 'Reads a page', reads: true },
    { name: 'find', about: 'Looks for words', reads: false, paid: true },
  ];
  const page = html({ catalog: { servers: [{ ...server, tool_list, without_asking: false }], presets: [] } });
  for (const text of ['Reads a page', 'only reads', 'Looks for words', 'costs money or credits, always asks', 'All of them, new ones too', 'Use without asking']) {
    expect(page).toContain(text);
  }
  const boxes = page.match(/<input type="checkbox" class[^>]*>/g) ?? [];
  expect(boxes.map((box) => box.includes('checked=""'))).toEqual([false, true, false]);
  expect(page.match(/M5\.6 9h6\.8/g)).toHaveLength(1); // a dash: only some of all are on
  expect(page).not.toContain('Separate names with commas');
  const all = html({ catalog: { servers: [{ ...server, allow_tools: [] }], presets: [] } });
  expect(all).toContain('2 of 2 on');
  expect(all).not.toContain('Use without asking'); // an older engine doesn't know it
  expect(all).not.toContain('<details open');
  // Just connected: he chooses at once, with any connector.
  const now = html({ added: server.name, catalog: { servers: [{ ...server, allow_tools: [] }], presets: [], notes: ['"x.y" was left out'] } });
  expect(now).toContain('<details open');
  expect(now).toContain('was left out');
  expect(all).not.toContain('Search all tools');
  const many = Array.from({ length: 40 }, (_, i) => `tool_${i}`);
  expect(html({ catalog: { servers: [{ ...server, tools: many, allow_tools: [] }], presets: [] } })).toContain('Search all tools');
  const later = html({ catalog: { servers: [{ ...server, tools: [] }], presets: [] } });
  expect(later).toContain('Connect it first');
});

test('a missing tool cache can be reconnected or disabled and a risky command cannot run', () => {
  const stale = { ...server, status: 'reconnect_required' };
  const page = html({ catalog: { servers: [stale], presets: [] } });
  expect(page).toContain('Reconnect required');
  expect(page).toContain('>Reconnect<');
  expect(page).toContain('>Disconnect<');
  const risky = { ...stale, transport: 'stdio' as const, command: '/opt/docs', args: ['--token', 'REDACTED'] };
  const blocked = html({ catalog: { servers: [risky], presets: [] } });
  expect(blocked).not.toContain('REDACTED');
  expect(blocked).toContain('Cannot safely preview');
  expect(blocked).not.toContain('>Reconnect<');
  expect(blocked).toContain('>Remove<');
});

test('custom registration offers either URL or executable and JSON arguments, without credentials', () => {
  const draft = { name: 'new', transport: 'http' as const, target: '', args: '', tools: '' };
  const remote = html({ draft });
  expect(remote).toContain('Server URL');
  expect(remote).not.toContain('Executable path');
  expect(remote).not.toContain('type="password"');
  expect(remote.match(/Tools Regent may use/g)).toHaveLength(2); // the connected one's list, no field in the form
  const local = html({ draft: { ...draft, transport: 'stdio' }, draftError: 'Invalid arguments' });
  expect(local).toContain('Executable path');
  expect(local).toContain('Arguments (JSON array)');
  expect(local).toContain('Invalid arguments');
  expect(local).not.toContain('Server URL');
});

test('the pending confirmation offers a safe way out and disables other controls', () => {
  const page = html({ pending: { title: 'Remove docs?', description: 'Remove server settings.', confirmLabel: 'Remove', safe: false } });
  expect(page).toContain('role="alertdialog"');
  expect(page).toContain('Remove docs?');
  expect(page).toContain('Cancel');
  expect(page).toMatch(/role="switch"[^>]*disabled/);
});

test('a search typed above the panel filters it, and the panel shows no second search field', () => {
  const vm: McpState = {
    catalog: {
      servers: [server, { ...server, name: 'notes' }],
      presets: [{ id: 'stripe', label: 'Stripe', status: 'available', docs: 'https://example.org', url: 'https://example.org/s' }],
    },
    busy: false, edit: () => {}, addCustom: () => {}, refresh: () => {}, request: () => {}, confirm: () => {}, cancel: () => {},
  };
  const page = (query?: string) => renderToStaticMarkup(<McpPanel vm={vm} query={query} />);
  expect(page()).toContain('type="search"');
  expect(page('')).not.toContain('type="search"');
  expect(page('')).toContain('Stripe');
  expect(page('notes')).toContain('Disconnect notes');
  expect(page('notes')).not.toContain('Disconnect docs');
  expect(page('notes')).not.toContain('Clear filters');
  expect(page('stripe')).not.toContain('Disconnect');
  expect(page('stripe')).not.toContain('None yet');
});
