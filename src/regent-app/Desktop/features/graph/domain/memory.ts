// The memory graph as the page needs it: checked nodes and edges, a title a
// person can read for each, search, and what a memory is linked to. The
// Library's pages come in the same shape. Pure.

/** What the page shows: what Regent remembers, or the owner's Library. */
export type GraphSource = 'memory' | 'library';

/** One line of a Library page. */
export interface Claim {
  readonly claim: string;
  /** The file or web page it came from; `null` for what a person wrote. */
  readonly source: string | null;
}

export interface GraphNode {
  readonly id: string;
  readonly kind: string;
  /** What to call it: its own name, or the first line of what it says. */
  readonly name: string;
  /** True when the name came with the data, so it adds to the content. */
  readonly named: boolean;
  readonly content: string;
  readonly degree: number;
  /** When it was remembered, in Unix epoch seconds. An older engine doesn't say. */
  readonly at?: number;
  /** A Library page's lines. Undefined for a memory. */
  readonly claims?: readonly Claim[];
}

/** The point in the middle of what Regent knows about you. Its texts, `about:…`,
 * are written on the Agents page. */
export const YOU = 'about:you';
export const isAboutYou = (id: string): boolean => id.startsWith('about:');

export interface GraphEdge {
  readonly src: string;
  readonly dst: string;
  readonly relation: string;
  readonly weight: number;
}

export interface MemoryGraph {
  readonly nodes: readonly GraphNode[];
  readonly edges: readonly GraphEdge[];
  /** The Library only: how many files and web pages it was made from, and where it is. */
  readonly sources?: number;
  readonly folder?: string;
}

const MARKDOWN = /^\s*(?:[-*>]\s+|\d+[.)]\s+)*|\*\*|`/g;

/** The first line that says something: headings and list marks dropped. Facts
 * about the user all start "User …", which tells them apart from nothing. */
export function titleOf(kind: string, content: string): string {
  const lines = content.split('\n').filter((line) => line.trim() !== '');
  const line = lines.find((l) => !/^\s*#/.test(l)) ?? lines[0] ?? '';
  let title = line.replace(/^\s*#+\s*/, '').replace(MARKDOWN, '').trim();
  if (kind === 'user') title = title.replace(/^(?:the\s+)?user(?:['’]s)?\s+(?=\S)/i, '');
  return title.charAt(0).toUpperCase() + title.slice(1);
}

/** Most memories have no name, and a conversation is named after its session
 * id. Neither is something to show a person, so those take their first line. */
function toNode(raw: Record<string, unknown>): Omit<GraphNode, 'degree'> {
  const id = raw.id as string;
  const kind = str(raw.kind, 'memory');
  const claims = Array.isArray(raw.claims) ? records(raw.claims).map(toClaim) : undefined;
  const content = claims?.map((c) => c.claim).join('\n') ?? str(raw.content);
  const given = str(raw.name).trim();
  const named = given !== '' && !given.startsWith('episode:');
  const at = typeof raw.created_at === 'number' ? raw.created_at : undefined;
  return { id, kind, content, named, claims, at, name: named ? given : titleOf(kind, content) || given || id };
}

const toClaim = (raw: Record<string, unknown>): Claim => ({
  claim: str(raw.claim),
  source: typeof raw.source === 'string' ? raw.source : null,
});

const str = (v: unknown, fallback = ''): string => (typeof v === 'string' ? v : fallback);
const records = (v: unknown): Record<string, unknown>[] =>
  Array.isArray(v) ? v.filter((x) => typeof x === 'object' && x !== null) : [];

/** What `memory.graph` or `library.graph` answered, checked: anything malformed is left out. `you` is the App's word for the person. */
export function toGraph(value: unknown, you = 'You'): MemoryGraph {
  const v = (value ?? {}) as Record<string, unknown>;
  const nodes = records(v.nodes).filter((n) => typeof n.id === 'string').map(toNode);
  const known = new Set(nodes.map((n) => n.id));
  const edges = records(v.edges)
    .filter((e) => known.has(e.src as string) && known.has(e.dst as string))
    .map((e) => ({
      src: e.src as string,
      dst: e.dst as string,
      relation: str(e.relation),
      weight: typeof e.weight === 'number' ? e.weight : 1,
    }));
  const degrees = computeDegrees(nodes, edges);
  return {
    nodes: nodes.map((n) => ({ ...n, ...(n.id === YOU && { name: you }), degree: degrees.get(n.id) ?? 0 })),
    edges,
    ...(typeof v.sources === 'number' && { sources: v.sources }),
    ...(typeof v.folder === 'string' && { folder: v.folder }),
  };
}

/** Incident-edge count per node id; both endpoints count. */
export function computeDegrees(
  nodes: readonly { id: string }[],
  edges: readonly GraphEdge[],
): Map<string, number> {
  const degrees = new Map<string, number>(nodes.map((n) => [n.id, 0]));
  for (const e of edges)
    for (const id of [e.src, e.dst]) if (degrees.has(id)) degrees.set(id, degrees.get(id)! + 1);
  return degrees;
}

/** Lower case, without accents, so "ines" finds "Inés". */
const fold = (s: string): string => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();

/** Memories holding every word of the query, best first: a match in the title
 * beats one in the text, then the better connected memory wins. */
export function searchNodes(nodes: readonly GraphNode[], query: string, kind?: string): GraphNode[] {
  const words = fold(query).split(/\s+/).filter((w) => w !== '');
  const hits: { node: GraphNode; score: number }[] = [];
  for (const node of nodes) {
    if (kind !== undefined && node.kind !== kind) continue;
    const name = fold(node.name);
    const all = `${name}\n${fold(node.content)}`;
    if (!words.every((w) => all.includes(w))) continue;
    const inName = words.filter((w) => name.includes(w)).length;
    const starts = words.length > 0 && name.startsWith(words[0]) ? 1 : 0;
    hits.push({ node, score: inName + starts });
  }
  return hits.sort((a, b) => b.score - a.score || b.node.degree - a.node.degree).map((h) => h.node);
}

/** Every kind in the graph with how many memories it has, biggest first. */
export function countKinds(nodes: readonly GraphNode[]): { kind: string; count: number }[] {
  const counts = new Map<string, number>();
  for (const n of nodes) counts.set(n.kind, (counts.get(n.kind) ?? 0) + 1);
  return [...counts].map(([kind, count]) => ({ kind, count })).sort((a, b) => b.count - a.count);
}

export interface LinkGroup {
  readonly relation: string;
  readonly nodes: readonly GraphNode[];
}

/** What a memory is linked to, grouped by how, the strongest link first. A
 * pair linked twice is listed once, under its first relation. */
export function linksOf(id: string, graph: MemoryGraph): LinkGroup[] {
  const byId = new Map(graph.nodes.map((n) => [n.id, n]));
  const groups = new Map<string, GraphNode[]>();
  const seen = new Set([id]);
  const mine = graph.edges.filter((e) => e.src === id || e.dst === id).sort((a, b) => b.weight - a.weight);
  for (const e of mine) {
    const other = byId.get(e.src === id ? e.dst : e.src);
    if (other === undefined || seen.has(other.id)) continue;
    seen.add(other.id);
    const group = groups.get(e.relation);
    if (group === undefined) groups.set(e.relation, [other]);
    else group.push(other);
  }
  return [...groups].map(([relation, nodes]) => ({ relation, nodes }));
}

/** A page's lines under the source they came from, in the page's order. */
export function bySource(claims: readonly Claim[]): { source: string | null; lines: string[] }[] {
  const groups = new Map<string | null, string[]>();
  for (const { claim, source } of claims) groups.set(source, [...(groups.get(source) ?? []), claim]);
  return [...groups].map(([source, lines]) => ({ source, lines }));
}
