// The coding sessions at work for this chat: the one that writes, and the one
// that tries big work out. Each has a session of its own, and nothing of what it
// did was shown (2026-12-30).

const STEPS = new Set([
  "tool.start",
  "tool.complete",
  "code.checking",
  "code.verify",
  "code.reverted",
]);

/** Says for each event of another session whether it belongs in this chat. */
export function followCode() {
  let active = false;
  const sessions = new Set<unknown>();
  return {
    /** An event of the chat itself. */
    own(method: string, params: Record<string, unknown>): void {
      if (params.tool !== "code_task") return;
      if (method === "tool.start") active = true;
      if (method === "tool.complete") {
        active = false;
        sessions.clear();
      }
    },
    belongs(method: string, params: Record<string, unknown>): boolean {
      if (active && (method === "code.started" || method === "code.checking"))
        sessions.add(params.session_id);
      return sessions.has(params.session_id) && STEPS.has(method);
    },
  };
}
