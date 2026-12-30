import { useEffect, useState, useSyncExternalStore } from 'react';
import { t } from '@/shared/i18n/t';
import { isTauri } from '@/shared/infrastructure/rpc/client';
import type { savedSetting } from './effortStore';
import {
  type FastMode, fastMode, fastStore, store, swarmAgentsStore, swarmStore, thinkingStore, type WithoutThinking, withoutThinking,
} from './settings';

/** A saved setting, read again when the window comes back to the front: the
 * CLI may have changed it. */
function useSetting<T>(setting: ReturnType<typeof savedSetting<T>>) {
  useEffect(() => {
    if (!isTauri()) return;
    const sync = () => void setting.refresh();
    sync();
    window.addEventListener('focus', sync);
    return () => window.removeEventListener('focus', sync);
  }, [setting]);
  return useSyncExternalStore(setting.subscribe, setting.get, setting.get);
}

/** The one saved effort. */
export const useEffort = () => useSetting(store);
/** Whether the model may think. */
export const useThinking = () => useSetting(thinkingStore);

/** What the current model does with a switch, asked once it is saved that way. */
function useAnswer<T>(when: boolean, ask: () => Promise<T>): T | undefined {
  const [does, setDoes] = useState<T>();
  useEffect(() => {
    if (!when) return;
    let current = true;
    void ask().then((answer) => { if (current) setDoes(answer); });
    return () => { current = false; };
  }, [when, ask]);
  return does;
}
const stops = (): Promise<WithoutThinking> => withoutThinking().catch(() => 'unknown');
const quick = (): Promise<FastMode> => fastMode().catch(() => 'no');

/** Fast mode, and what it does for the current model. */
export function useFastWords() {
  const s = t().effort.fast;
  const { value: on, saving, error } = useSetting(fastStore);
  const does = useAnswer(on && !saving, quick);
  /** `does`: known only while it is on. */
  return { on, error, does: on ? does : undefined, words: on ? s.on[does ?? 'yes'] : s.off };
}

/** Thinking, and what it means for the current model: some can't stop, so
 *  Regent asks them for the least and says so. */
export function useThinkingWords() {
  const s = t().effort.thinking;
  const { value: on, saving, error } = useThinking();
  const does = useAnswer(!on && !saving, stops);
  return { on, error, does: on ? undefined : does, words: on ? s.on : does === undefined ? s.off : s.without[does] };
}

/** Several agents on one request, and what the switch means at this effort. */
export function useSwarm() {
  const s = t().effort.swarm;
  const on = useSetting(swarmStore);
  const agents = useSetting(swarmAgentsStore);
  const effort = useEffort().value;
  const thinks = useThinking().value;
  const ultra = effort === 'ultra' && thinks;
  return {
    on: on.value,
    agents: agents.value,
    error: on.error ?? agents.error,
    /** The number matters now: requests are shared out between that many. */
    shares: on.value || ultra,
    words: on.value ? s.on(agents.value) : ultra ? s.ultra(agents.value) : s.off,
  };
}
