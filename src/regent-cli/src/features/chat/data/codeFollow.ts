// The coding session at work for this chat. It has a session of its own, and
// nothing of what it did was shown (2026-12-30).

const STEPS = new Set(["tool.start", "tool.complete", "code.verify", "code.reverted"]);

/** Says for each event of another session whether it belongs in this chat. */
export function followCode() {
  let active = false;
  let session: unknown;
  return {
    /** An event of the chat itself. */
    own(method: string, params: Record<string, unknown>): void {
      if (params.tool !== "code_task") return;
      if (method === "tool.start") active = true;
      if (method === "tool.complete") [active, session] = [false, undefined];
    },
    belongs(method: string, params: Record<string, unknown>): boolean {
      if (active && method === "code.started") session = params.session_id;
      return session !== undefined && params.session_id === session && STEPS.has(method);
    },
  };
}
