export const efforts = ['default', 'low', 'medium', 'high', 'xhigh', 'max', 'ultra'] as const;
export type Effort = (typeof efforts)[number];
type Snapshot<T> = { value: T; saving: boolean; error?: string };
type Settings<T> = { read(): Promise<unknown>; save(value: T): Promise<void> };

export function asEffort(value: unknown): Effort {
  return efforts.find((e) => e === value) ?? 'default';
}

export const effortStore = (settings: Settings<Effort>) => savedSetting<Effort>('default', asEffort, settings);

// Several controls edit one profile setting. Serialize writes so rapid
// changes can't leave the engine on a previous selection.
export function savedSetting<T>(start: T, parse: (value: unknown) => T, settings: Settings<T>) {
  let saved = start;
  let state: Snapshot<T> = { value: saved, saving: false };
  let version = 0;
  let pending = Promise.resolve();
  const watchers = new Set<() => void>();
  const publish = (next: Snapshot<T>) => {
    state = next;
    watchers.forEach((notify) => notify());
  };
  return {
    get: () => state,
    subscribe(notify: () => void) {
      watchers.add(notify);
      return () => { watchers.delete(notify); };
    },
    async refresh() {
      if (state.saving) return;
      const id = ++version;
      try {
        const value = parse(await settings.read());
        if (id !== version) return;
        saved = value;
        publish({ value, saving: false });
      } catch (e) {
        if (id === version) publish({ value: saved, saving: false, error: String(e) });
      }
    },
    select(value: T) {
      const id = ++version;
      publish({ value, saving: true });
      pending = pending.then(async () => {
        try {
          await settings.save(value);
          saved = value;
          if (id === version) publish({ value, saving: false });
        } catch (e) {
          if (id === version) publish({ value: saved, saving: false, error: String(e) });
        }
      });
      return pending;
    },
    settled: () => pending,
  };
}
