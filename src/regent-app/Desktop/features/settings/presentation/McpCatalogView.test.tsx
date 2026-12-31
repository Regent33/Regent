import { expect, test } from 'bun:test';
import { existsSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { renderToStaticMarkup } from 'react-dom/server';
import presets from '../../../../../shared/contracts/mcpPresets.json';
import { browse, lookup, setupDraft, savedBrand } from '../domain/connectorCatalog';
import { McpCatalogView } from './McpCatalogView';

test('catalog has one local product mark per connector and all setup routes', () => {
  expect(new Set(presets.map(p => p.id)).size).toBe(125);
  expect(presets).toHaveLength(125);
  for (const p of presets) {
    expect(p.icon).toMatch(/^[a-z0-9-]+\.(png|svg)$/);
    expect(existsSync(fileURLToPath(new URL('../../../public/connectors/' + p.icon, import.meta.url)))).toBe(true);
    expect(lookup(p)?.id).toBe(p.id);
    if (!p.url) expect(setupDraft(p)?.name).toBe(p.id);
  }
  // Voice occupies the editor's default port on Windows.
  expect(setupDraft(presets.find(p => p.id === 'unreal-engine')!)?.target).toBe('');
  const google = presets.find(p => p.id === 'google-docs')!;
  expect(lookup({ ...google, url: 'https://other.example' })).toBeUndefined();
  expect(lookup({ ...google, id: '../other' })).toBeUndefined();
});

test('search handles multi-word labels, aliases and categories together', () => {
  const ids = (query: string, filter = '') => browse(presets, query, filter).flatMap(group => group.items.map(p => p.id));
  expect(ids('  DoCs GooGle ')).toEqual(['google-docs']);
  expect(ids('playwright')).toEqual(['playwright']);
  expect(ids('Adobe', 'creative')).toHaveLength(3);
  expect(ids('google', 'payments')).toEqual([]);
  expect(ids('resolve mcp')).toEqual(['davinci-resolve']);
  expect(ids('aws')).toEqual(['aws']);
  expect(ids('roblox')).toEqual(['roblox-studio']);
  expect(ids('', 'games')).toHaveLength(14);
  expect(ids('', 'media')).toHaveLength(18);
  expect(ids('kling')).toEqual(['kling', 'kling-china']);
  expect(ids('music')).toContain('epidemic-sound');
});

test('the catalog can be searched and expanded with keyboard controls', () => {
  const page = renderToStaticMarkup(<McpCatalogView catalog={{ servers: [], presets, oauth: true }}
    request={() => {}} edit={() => {}} disabled={false} />);
  expect(page).toContain('type="search"');
  expect(page).toContain('aria-expanded=');
  expect(page).toContain('Google Docs');
  expect(page).toContain('/connectors/davinci-resolve.png');
  expect(page).toContain('Set up Playwright');
  expect(page).toContain('Add (Google Docs)');
  expect(page).not.toContain('Coming later');
});

test('login is gated on engine support and a reviewed HTTPS server', () => {
  const legacy = renderToStaticMarkup(<McpCatalogView catalog={{ servers: [], presets }}
    request={() => {}} edit={() => {}} disabled={false} />);
  expect(legacy).not.toContain('Add (Google Docs)');
  expect(legacy).toContain('Add (Microsoft Learn)');
});

test('saved connectors only carry the logo of the reviewed endpoint or exact installed adapter', () => {
  const docs = presets.find(p => p.id === 'google-docs')!;
  const local = { ...presets.find(p => p.id === 'playwright')!, command: '/opt/node', args: ['playwright.js'] };
  expect(savedBrand({name: 'work', url: docs.url}, presets)?.id).toBe('google-docs');
  expect(savedBrand({name: docs.id, url: 'https://example.com'}, presets)).toBeUndefined();
  // Payhip is reached through Zapier's address, so the name tells the two apart.
  const zapier = presets.find(p => p.id === 'zapier')!;
  expect(savedBrand({name: 'payhip', url: zapier.url}, presets)?.id).toBe('payhip');
  expect(savedBrand({name: 'zapier', url: zapier.url}, presets)?.id).toBe('zapier');
  expect(savedBrand({name: 'work', url: zapier.url}, presets)?.id).toBe('zapier');
  expect(savedBrand({name: 'playwright', command: local.command, args: local.args}, [local])?.id).toBe('playwright');
  expect(savedBrand({name: 'playwright', command: local.command, args: ['other.js']}, [local])).toBeUndefined();
});

test('a service that spends credits says so before it is added', () => {
  const page = (id: string) => renderToStaticMarkup(<McpCatalogView request={() => {}} edit={() => {}} disabled={false}
    catalog={{ servers: [], presets: presets.filter(p => p.id === id), oauth: true }} />);
  expect(page('higgsfield')).toContain('Uses your credits there. Regent asks first.');
  expect(page('hugging-face')).not.toContain('credits');
});
