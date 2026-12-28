// When a chat turn makes a project, the app opens it in Create. Pure: given
// one deacon event, the session on screen and the current path, where to go.
import { slugFromResult } from './project';

interface EventLike {
  readonly method: string;
  readonly params: { readonly session_id?: string } & Record<string, unknown>;
}

/** `/create/<slug>` for a successful `create_project` in the session the app
 * is showing, unless that page is already open. Another session's work (a
 * background job, a chat platform) never moves the screen. */
export function autoOpenTarget(
  event: EventLike,
  activeSessionId: string | undefined,
  path: string,
): string | undefined {
  const p = event.params;
  if (event.method !== 'tool.complete' || p.tool !== 'create_project' || p.is_error === true) return undefined;
  if (activeSessionId === undefined || p.session_id !== activeSessionId) return undefined;
  const slug = slugFromResult(p.result_summary);
  if (slug === undefined) return undefined;
  const target = `/create/${slug}`;
  return path === target ? undefined : target;
}
