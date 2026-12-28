// What `import.list` and `import.start` say, and which chats a choice means.

export type ToolId = 'claude-code' | 'codex';
export type ChatState = 'new' | 'grown' | 'copied' | 'continued';

export interface OldChat {
  readonly id: string;
  readonly title: string;
  readonly project?: string;
  /** When it was last used, in ms. */
  readonly usedAt: number;
  readonly state: ChatState;
}

export interface LeftOut {
  readonly file: string;
  readonly why: string;
}

export interface Listing {
  readonly chats: readonly OldChat[];
  /** Files nobody can read as a chat. */
  readonly leftOut: readonly LeftOut[];
  /** How many chats the last import brought, while it can be taken back. */
  readonly undo: number;
}

export interface Report {
  readonly added: number;
  readonly updated: number;
  readonly leftOut: readonly LeftOut[];
}

export interface Project {
  readonly path?: string;
  /** Its folder's own name. */
  readonly name: string;
  readonly chats: readonly OldChat[];
}

type Fields = Record<string, unknown>;
const fields = (value: unknown): Fields => (typeof value === 'object' && value !== null ? (value as Fields) : {});
const rows = (value: unknown): Fields[] => (Array.isArray(value) ? value.map(fields) : []);
const count = (value: unknown): number => (typeof value === 'number' ? value : 0);
const files = (value: unknown): LeftOut[] => rows(value).map((s) => ({ file: String(s.file), why: String(s.why) }));
const STATES: readonly unknown[] = ['new', 'grown', 'copied', 'continued'];

export function toListing(value: unknown): Listing {
  const v = fields(value);
  const chats = rows(v.chats).flatMap((c): OldChat[] => {
    if (typeof c.id !== 'string' || typeof c.title !== 'string' || !STATES.includes(c.state)) return [];
    const project = typeof c.project === 'string' ? { project: c.project } : {};
    return [{ id: c.id, title: c.title, ...project, usedAt: count(c.used_at) * 1000, state: c.state as ChatState }];
  });
  return { chats, leftOut: files(v.skipped), undo: count(v.undo) };
}

export function toReport(value: unknown): Report {
  const v = fields(value);
  return { added: count(v.added), updated: count(v.updated), leftOut: files(v.skipped) };
}

/** Not here yet, or longer than the copy that is. */
export const isFresh = (chat: OldChat): boolean => chat.state === 'new' || chat.state === 'grown';

const lastPart = (path: string): string => path.split(/[\\/]/).filter(Boolean).at(-1) ?? path;

/** The chats by project, the one used last first. */
export function toProjects(chats: readonly OldChat[], noProject: string): readonly Project[] {
  const found = new Map<string | undefined, OldChat[]>();
  for (const chat of chats) {
    const same = found.get(chat.project);
    if (same === undefined) found.set(chat.project, [chat]);
    else same.push(chat);
  }
  const last = (project: Project): number => project.chats[0].usedAt;
  return [...found]
    .map(([path, some]) => ({
      ...(path !== undefined && { path }),
      name: path === undefined ? noProject : lastPart(path),
      chats: some.sort((a, b) => b.usedAt - a.usedAt),
    }))
    .sort((a, b) => last(b) - last(a));
}

export function chatsThatFit(chats: readonly OldChat[], query: string, since: number): readonly OldChat[] {
  const q = query.trim().toLowerCase();
  return chats.filter((c) => c.usedAt >= since && `${c.title} ${c.project ?? ''}`.toLowerCase().includes(q));
}

/** Ticks all of `ids`, or unticks them when all of them were ticked. */
export function toggled(picked: ReadonlySet<string>, ids: readonly string[]): ReadonlySet<string> {
  const next = new Set(picked);
  const all = ids.every((id) => next.has(id));
  for (const id of ids) {
    if (all) next.delete(id);
    else next.add(id);
  }
  return next;
}
