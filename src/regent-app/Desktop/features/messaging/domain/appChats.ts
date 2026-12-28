// Which chats came in over which messaging app.
import type { SessionRow } from '@/features/shell/viewmodels/useSessions';

/** What Regent itself starts; anything else came in over an app. */
const OWN = new Set([
  '', 'deacon', 'daemon', 'desktop', 'cli', 'code', 'background', 'delegate', 'review', 'curator', 'cron', 'board',
]);

export function chatsByApp(sessions: readonly SessionRow[]): ReadonlyMap<string, readonly SessionRow[]> {
  const apps = new Map<string, SessionRow[]>();
  for (const session of sessions) {
    const source = session.source ?? '';
    if (OWN.has(source)) continue;
    const list = apps.get(source);
    if (list === undefined) apps.set(source, [session]);
    else list.push(session);
  }
  return apps;
}
