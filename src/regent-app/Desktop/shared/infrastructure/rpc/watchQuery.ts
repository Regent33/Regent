// Reads only: coalesce notifications and polling, dropping superseded reads.
export function watchQuery<T>(
  read: () => Promise<T>,
  publish: (value: T) => void,
  subscribe: (refresh: () => void) => () => void,
  intervalMs: number,
) {
  let closed = false;
  let running = false;
  let dirty = false;
  const refresh = () => {
    if (closed) return;
    dirty = true;
    if (running) return;
    running = true;
    void (async () => {
      try {
        while (!closed && dirty) {
          dirty = false;
          // RPC reads return Result on failure; they never throw.
          const value = await read();
          if (!closed && !dirty) publish(value);
        }
      } finally { running = false; }
    })();
  };
  const unsubscribe = subscribe(refresh);
  const timer = setInterval(() => { if (!running) refresh(); }, intervalMs);
  refresh();
  return {
    refresh,
    close: () => {
      closed = true;
      clearInterval(timer);
      unsubscribe();
    },
  };
}
