// The tools an agent may use, as people think of them. An agent keeps a list of
// tool names (`agents.set tools: "a,b"`); each group stands for several. Pure.
import { plainName } from '@/shared/ui/toolName';

/** The groups an agent on the board can really use, and the tools in each. */
export const TOOL_GROUPS = {
  files: ['read_file', 'write_file', 'file_edit', 'apply_patch', 'search_files', 'code_map', 'glob', 'ls'],
  documents: ['read_document', 'create_document'],
  search: ['web_search'],
  pages: ['web_fetch'],
  terminal: ['terminal'],
  pictures: ['vision_analyze', 'image_generation'],
  sums: ['calc', 'convert', 'date_calc', 'current_time'],
} as const;
export type ToolGroup = keyof typeof TOOL_GROUPS;
export const GROUPS: readonly ToolGroup[] = ['files', 'documents', 'search', 'pages', 'terminal', 'pictures', 'sums'];

const listed = (tools: string | null): readonly string[] =>
  (tools ?? '').split(',').map((name) => name.trim()).filter((name) => name !== '');

export const hasGroup = (tools: string | null, group: ToolGroup): boolean => {
  const own = listed(tools);
  return TOOL_GROUPS[group].every((name) => own.includes(name));
};

/** Names on the list that no whole group stands for: set in the terminal, or by Regent. */
export function others(tools: string | null): readonly string[] {
  const covered = new Set<string>(GROUPS.filter((group) => hasGroup(tools, group)).flatMap((group) => TOOL_GROUPS[group]));
  return listed(tools).filter((name) => !covered.has(name));
}

export const hasTool = (tools: string | null, name: string): boolean => listed(tools).includes(name);

/** One tool an agent can be given (`tools.list { for: 'agents' }`). */
export interface AgentTool {
  readonly name: string;
  readonly about: string;
  /** Switched off for everybody on the Skills & Tools page. */
  readonly off: boolean;
}

/** `apply_patch` as people write it: Apply patch. */
export const toolLabel = plainName;

/** The first sentence: the rest is written for the model. */
export const firstSentence = (about: string): string => about.split(/(?<=[.!?])\s|\n/)[0]?.trim() ?? '';

/** The tools with every word of `query` in their name or description, names first. */
export function findTools(tools: readonly AgentTool[], query: string): readonly AgentTool[] {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  const has = (text: string) => words.every((word) => text.toLowerCase().includes(word));
  const name = (tool: AgentTool) => `${tool.name} ${toolLabel(tool.name)}`;
  const named = tools.filter((tool) => has(name(tool)));
  return [...named, ...tools.filter((tool) => !named.includes(tool) && has(`${name(tool)} ${tool.about}`))];
}

/** The list with a group (or one name) put in or taken out. */
export function toggled(tools: string | null, names: readonly string[], on: boolean): string {
  const rest = listed(tools).filter((name) => !names.includes(name));
  return (on ? [...rest, ...names] : rest).join(',');
}
