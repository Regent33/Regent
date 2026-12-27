// Errors of the App itself, which only its own window knew about, go to the
// engine's log (Settings, Logs). The first few: one that repeats fills a disk.
import { deaconRequest } from '@/shared/infrastructure/rpc/client';

const MOST = 20;

type Send = (method: string, params: { place: string; message: string }) => Promise<unknown>;

export function keepErrors(target: Pick<Window, 'addEventListener'> = window, send: Send = deaconRequest): void {
  let sent = 0;
  const note = (message: string) => {
    if (++sent > MOST) return;
    void send('logs.note', { place: globalThis.location?.pathname ?? '', message }).catch(() => undefined);
  };
  target.addEventListener('error', (e) => note(`${e.message} (${e.filename.split('/').at(-1)}:${e.lineno})`));
  target.addEventListener('unhandledrejection', (e) => {
    const why: unknown = e.reason;
    note(why instanceof Error ? `${why.name}: ${why.message}` : String(why));
  });
}
