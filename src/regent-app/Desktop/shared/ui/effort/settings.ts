import { deaconRequest } from '@/shared/infrastructure/rpc/client';
import { effortStore, savedSetting } from './effortStore';

async function ask<T>(method: string, params: Record<string, unknown> = {}): Promise<T> {
  const response = await deaconRequest<T>(method, params);
  if (!response.ok) throw new Error(response.error.message);
  return response.value;
}

type Model = { effort?: unknown; thinking?: unknown; fast?: unknown };
const model = async (): Promise<Model | undefined> => (await ask<{ model?: Model }>('config.get')).model;

export const store = effortStore({
  read: async () => (await model())?.effort,
  save: async (value) => void (await ask('config.set', { path: 'model.effort', value })),
});

/** Whether the model may think. The engine leaves it out while it is on. */
export const thinkingStore = savedSetting(true, (value) => value !== false, {
  read: async () => (await model())?.thinking,
  save: async (value) => void (await ask('config.set', { path: 'model.thinking', value })),
});

/** Fast mode: the provider's quicker queue. The engine leaves it out while it is off. */
export const fastStore = savedSetting(false, (value) => value === true, {
  read: async () => (await model())?.fast,
  save: async (value) => void (await ask('config.set', { path: 'model.fast', value })),
});

/** Several agents on one request (`swarm.*`): whether Regent looks for work to
 * share out, and how many of them work at once. The engine leaves both out until
 * somebody changes one. Ultra goes by the same number. */
type Swarm = { enabled?: unknown; agents?: unknown };
const swarm = async (): Promise<Swarm | undefined> => (await ask<{ swarm?: Swarm }>('config.get')).swarm;

export const SWARM = { fewest: 2, most: 20, start: 3 } as const;
const asAgents = (value: unknown): number =>
  typeof value === 'number' ? Math.min(SWARM.most, Math.max(SWARM.fewest, Math.round(value))) : SWARM.start;

export const swarmStore = savedSetting(false, (value) => value === true, {
  read: async () => (await swarm())?.enabled,
  save: async (value) => void (await ask('config.set', { path: 'swarm.enabled', value })),
});
export const swarmAgentsStore = savedSetting<number>(SWARM.start, asAgents, {
  read: async () => (await swarm())?.agents,
  save: async (value) => void (await ask('config.set', { path: 'swarm.agents', value })),
});

/** What the current model does with thinking turned off. */
export type WithoutThinking = 'stops' | 'least' | 'unknown';
export async function withoutThinking(): Promise<WithoutThinking> {
  const answer = (await ask<{ without_thinking?: string }>('model.get')).without_thinking;
  return answer === 'stops' || answer === 'least' ? answer : 'unknown';
}

/** Whether the current model has a quicker queue. OpenRouter `tries`: it has one
 * for some models, and uses the normal one for the rest. */
export type FastMode = 'yes' | 'tries' | 'no';
export async function fastMode(): Promise<FastMode> {
  const answer = (await ask<{ fast_mode?: string }>('model.get')).fast_mode;
  return answer === 'yes' || answer === 'tries' ? answer : 'no';
}

export function afterEffortSave(send: () => void) {
  const waiting = [store, thinkingStore, fastStore, swarmStore, swarmAgentsStore].filter((setting) => setting.get().saving);
  if (waiting.length > 0) void Promise.all(waiting.map((setting) => setting.settled())).then(send);
  else send();
}
