// Which conversation made which project, so reopening a project brings its
// conversation back. Kept in this browser only (a convenience, not state the
// app depends on): when it is empty or unreadable the page starts a fresh
// conversation about the project, which is why every edit names the project.
const KEY = 'regent.create.sessions';

/** Where the last idea stands that has made nothing yet: its conversation, a
 * space, and its words. No project's name has a colon. */
export const UNFINISHED = ':unfinished';

function read(): Record<string, string> {
  try {
    const parsed: unknown = JSON.parse(localStorage.getItem(KEY) ?? '{}');
    if (typeof parsed !== 'object' || parsed === null) return {};
    return Object.fromEntries(Object.entries(parsed).filter(([, v]) => typeof v === 'string')) as Record<string, string>;
  } catch {
    return {};
  }
}

export interface SessionBindings {
  readonly forget?: (slug: string) => void;
  readonly get: (slug: string) => string | undefined;
  readonly set: (slug: string, sessionId: string) => void;
}

export const sessionBindings: SessionBindings = {
  forget(slug) {
    const saved = read();
    delete saved[slug];
    try { localStorage.setItem(KEY, JSON.stringify(saved)); } catch { /* private mode */ }
  },
  get: (slug) => read()[slug],
  set(slug, sessionId) {
    try {
      localStorage.setItem(KEY, JSON.stringify({ ...read(), [slug]: sessionId }));
    } catch {
      // Private window or blocked storage: the conversation just is not remembered.
    }
  },
};
