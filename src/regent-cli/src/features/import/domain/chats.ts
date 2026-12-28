// What `import.list` found, by project and by date.

export interface Chat {
  id: string;
  title: string;
  project: string | null;
  started_at: number;
  used_at: number;
  bytes: number;
  /** `grown`: here already, and longer by now. `continued`: went on in Regent. */
  state: "new" | "grown" | "copied" | "continued";
}

export interface Project {
  name: string;
  chats: number;
  /** How many an import would copy. */
  fresh: number;
  last: number;
}

export const isFresh = (chat: Chat): boolean => chat.state === "new" || chat.state === "grown";

/** Newest first, with chats that name no folder under "no folder". */
export function byProject(chats: readonly Chat[]): Project[] {
  const found = new Map<string, Project>();
  for (const chat of chats) {
    const name = chat.project ?? "no folder";
    const project = found.get(name) ?? { name, chats: 0, fresh: 0, last: 0 };
    project.chats += 1;
    project.fresh += isFresh(chat) ? 1 : 0;
    project.last = Math.max(project.last, chat.used_at);
    found.set(name, project);
  }
  return [...found.values()].sort((a, b) => b.last - a.last);
}

const plain = (path: string): string =>
  path.replaceAll("\\", "/").replace(/\/+$/, "").toLowerCase();

/** `site`, `work/site` and `D:\work\site` all name `D:\work\site`. */
export function isProject(chat: Chat, wanted: string): boolean {
  const [path, name] = [plain(chat.project ?? ""), plain(wanted)];
  return name !== "" && (path === name || path.endsWith(`/${name}`));
}

/** `2026-12-01` as the start of that day here, in seconds. Null: not a date. */
export function dayStart(text: string): number | null {
  const parts = /^(\d{4})-(\d{2})-(\d{2})$/.exec(text)?.slice(1).map(Number);
  if (parts === undefined) return null;
  const [year = 0, month = 0, day = 0] = parts;
  const date = new Date(year, month - 1, day);
  const same = date.getMonth() === month - 1 && date.getDate() === day;
  return same ? date.getTime() / 1000 : null;
}
