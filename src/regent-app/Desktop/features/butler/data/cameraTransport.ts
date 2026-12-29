import { callHeaders } from './speechClient';
import { SPEECH_URL } from '@/shared/infrastructure/voice/ensure';

// All posts, including cleanup, target the session that opened this camera.
// Never let a slow frame arrive after an off request.
export function cameraTransport(headers = callHeaders(), fetcher: typeof fetch = fetch) {
  // Refused before the first frame, it would count as an error nobody handled.
  headers.catch(() => undefined);
  let pending = Promise.resolve();
  let revision = 0;
  function send(route: 'frame' | 'camera', body: Blob | string) {
    const mine = revision;
    pending = pending.then(async () => {
      const auth = await headers;
      if (!auth['x-call-session'] || mine !== revision) return;
      const res = await fetcher(`${SPEECH_URL}/call/${route}`, {
        method: 'POST',
        headers: typeof body === 'string' ? { ...auth, 'content-type': 'application/json' } : auth,
        body,
        redirect: 'error',
        signal: AbortSignal.timeout(2000),
      });
      if (!res.ok) console.warn('Regent camera upload failed', res.status);
    }).catch(() => { /* A missed local heartbeat expires by itself. */ });
    return pending;
  }
  return {
    frame: (blob: Blob) => send('frame', blob),
    status: (state: string, device: string) => {
      if (state === 'off' || state === 'black') revision++;
      return send('camera', JSON.stringify({ state, device: device.slice(0, 80) }));
    },
  };
}
