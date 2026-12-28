// When the just-sent message may echo. Its pictures get local previews first,
// so its first render shows them instead of a slot. But a decode never holds
// the echo for more than a beat: past `waitMs` it echoes anyway, and a later
// preview attaches to the row by itself (RegentImage subscribes). Echoes are
// chained, so a submit that waits never lets the next one jump ahead of it.
import { rememberLocalPreview } from '@/shared/state/localPreviews';

export const ECHO_WAIT_MS = 150;

/** Run `echo` after `after` (the previous submit's echo) and after `files`'
 * previews are remembered, or `waitMs` has passed. Returns the new chain. */
export function echoAfterPreviews(
  after: Promise<void>,
  files: readonly File[],
  echo: () => void,
  waitMs = ECHO_WAIT_MS,
): Promise<void> {
  // Start decoding now, not when the previous echo is done.
  const decoded = Promise.all(files.map((file) => rememberLocalPreview(file.name, file)));
  const ready =
    files.length === 0
      ? Promise.resolve()
      : Promise.race([decoded, new Promise((resolve) => setTimeout(resolve, waitMs))]);
  // The chain never rejects: one echo that throws must not stop every later one
  // (or the sends that wait on them) for the rest of the session.
  return Promise.all([after, ready])
    .then(() => echo())
    .catch((error) => console.error('[chat] echo failed', error));
}
