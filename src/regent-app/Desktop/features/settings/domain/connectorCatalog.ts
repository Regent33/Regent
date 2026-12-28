import definitions from '../../../../../shared/contracts/mcpPresets.json';
import { validTarget, type McpCatalog, type McpDraft, type McpPreset, type McpServer } from './mcp';

export const categories = {
  productivity: 'Productivity & files',
  collaboration: 'Communication',
  projects: 'Projects & CRM',
  developer: 'Development & cloud',
  automation: 'Automation & data',
  creative: 'Design, video & games',
  payments: 'Payments',
  other: 'Other',
} as const;

type Category = keyof typeof categories;

// Engine responses cannot inject paths, help links or branding for another endpoint.
export function lookup(preset: McpPreset) {
  return definitions.find(p => p.id === preset.id && p.label === preset.label
    && (p.url ?? undefined) === (preset.url ?? undefined));
}

export function savedBrand(
  server: Pick<McpServer, 'name' | 'url' | 'command' | 'args'>,
  presets: readonly McpPreset[],
) {
  if (server.url) {
    const same = definitions.filter(p => p.url === server.url);
    return same.find(p => p.id === server.name) ?? same[0];
  }
  if (!server.command) return;
  const match = presets.find(p => p.command === server.command && !p.url
    && JSON.stringify(p.args ?? []) === JSON.stringify(server.args ?? []));
  return match && lookup(match);
}

export function setupDraft(preset: McpPreset): McpDraft | undefined {
  const def = lookup(preset);
  if (preset.status !== 'setup_required' || !def || def.url) return;
  const transport = def.transport === 'stdio' ? 'stdio' : 'http';
  const target = transport === 'stdio' && preset.command && validTarget('stdio', preset.command)
    ? preset.command : def.target ?? '';
  const args = target && Array.isArray(preset.args) ? preset.args : def.args;
  return { name: def.id, transport, target, tools: '', args: args ? JSON.stringify(args) : '' };
}

export function browse(items: readonly McpPreset[], query: string, filter: string) {
  const words = query.toLowerCase().trim().split(/\s+/);
  const groups = new Map<Category, McpPreset[]>();
  for (const p of items) {
    const def = lookup(p);
    const category = (def?.category ?? 'other') as Category;
    if (filter && filter !== category) continue;
    const text = [p.id, p.label, categories[category], 'MCP', def?.hint,
      p.id === 'atlassian' ? 'jira confluence' : ''].join(' ').toLowerCase();
    if (!words.every(word => text.includes(word))) continue;
    const group = groups.get(category) ?? [];
    group.push(p);
    groups.set(category, group);
  }
  return (Object.keys(categories) as Category[]).flatMap(key => {
    const matches = groups.get(key);
    return matches ? [{ key, label: categories[key], items: matches.sort((a,b) => a.label.localeCompare(b.label)) }] : [];
  });
}

const found = (catalog: McpCatalog, query: string) =>
  new Set(browse(catalog.presets, query, '').flatMap(group => group.items.map(p => p.id)));

/** The saved servers a search finds: by name, by their tools, or as the product they are. */
export function findServers(catalog: McpCatalog, query: string): readonly McpServer[] {
  const words = query.toLowerCase().trim().split(/\s+/);
  const products = found(catalog, query);
  return catalog.servers.filter(server => products.has(server.name)
    || words.every(word => [server.name, ...server.tools].join(' ').toLowerCase().includes(word)));
}

/** How many connectors a search finds; one that is saved and in the catalog counts once. */
export function countConnectors(catalog: McpCatalog | undefined, query: string): number {
  if (!catalog) return 0;
  return new Set([...found(catalog, query), ...findServers(catalog, query).map(server => server.name)]).size;
}
