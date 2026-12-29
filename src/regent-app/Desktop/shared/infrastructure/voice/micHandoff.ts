// The two same-origin WebViews share only mic ownership. Each keeps its
// own conversation, permissions and media. A crashed overlay loses its lease.
const CHANNEL = 'regent.everywhere.mic';
const BEAT_MS = 2000;

export function holdEverywhereMic(): () => void {
  const channel = new BroadcastChannel(CHANNEL);
  const announce = () => channel.postMessage('held');
  channel.onmessage = ({ data }) => { if (data === 'query') announce(); };
  announce();
  const timer = setInterval(announce, BEAT_MS);
  let closed = false;
  return () => {
    if (closed) return;
    closed = true;
    clearInterval(timer);
    channel.postMessage('released');
    channel.close();
  };
}

export function watchEverywhereMic(update: (held: boolean) => void): () => void {
  const channel = new BroadcastChannel(CHANNEL);
  let held = false;
  let expiry: ReturnType<typeof setTimeout> | undefined;
  const change = (next: boolean) => {
    clearTimeout(expiry);
    if (next) expiry = setTimeout(() => change(false), 4 * BEAT_MS);
    if (held === next) return;
    held = next;
    update(next);
  };
  channel.onmessage = ({ data }) => {
    if (data === 'held' || data === 'released') change(data === 'held');
  };
  channel.postMessage('query');
  return () => {
    clearTimeout(expiry);
    channel.onmessage = null;
    channel.close();
  };
}
