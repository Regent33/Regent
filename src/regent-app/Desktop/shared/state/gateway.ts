'use client';
// The gateway: the program that answers in the messaging apps, also while this
// App is closed. The engine switches it and knows how it is doing
// (`gateway.status`, `gateway.set`), for the terminal as well, so what stands
// here is the running program's own word and never a guess of the App's.
import { useEffect } from 'react';
import { deaconRequest, isTauri } from '@/shared/infrastructure/rpc/client';
import { type Store, createStore, useStore } from '@/shared/state/store';

export interface GatewayTrouble {
  readonly code: string;
  readonly app?: string;
  readonly detail: string;
}

export interface Gateway {
  readonly state: 'stopped' | 'starting' | 'running' | 'failed';
  /** The messaging apps it answers in. */
  readonly apps: readonly string[];
  /** Where the apps that send to a web address reach it. */
  readonly address?: string;
  readonly trouble?: GatewayTrouble;
  readonly atLogin: boolean;
  /** The chats' own model; undefined when it is the App's. */
  readonly model?: string;
  readonly answersWith: string;
}

export interface GatewayState {
  readonly gateway?: Gateway;
  /** What was asked for and isn't answered yet. */
  readonly busy?: 'on' | 'off' | 'setting';
  readonly error?: string;
}

const word = (v: unknown): string | undefined => (typeof v === 'string' && v !== '' ? v : undefined);

export function toGateway(raw: unknown): Gateway | undefined {
  if (typeof raw !== 'object' || raw === null) return undefined;
  const v = raw as Record<string, unknown>;
  const state = (['stopped', 'starting', 'running', 'failed'] as const).find((s) => s === v.state);
  if (state === undefined) return undefined;
  const trouble = v.trouble as Record<string, unknown> | null | undefined;
  return {
    state,
    apps: Array.isArray(v.apps) ? v.apps.filter((a): a is string => typeof a === 'string') : [],
    address: word(v.address),
    trouble:
      typeof trouble === 'object' && trouble !== null
        ? { code: word(trouble.code) ?? 'ended', app: word(trouble.app), detail: word(trouble.detail) ?? '' }
        : undefined,
    atLogin: v.at_login === true,
    model: word(v.model),
    answersWith: word(v.answers_with) ?? '',
  };
}

const store: Store<GatewayState> = createStore<GatewayState>({});

async function ask(method: string, params: Record<string, unknown>): Promise<void> {
  const answer = await deaconRequest(method, params);
  if (answer.ok) store.setState({ gateway: toGateway(answer.value), error: undefined });
  else store.setState({ error: answer.error.message });
}

async function look(): Promise<void> {
  if (isTauri() && store.getState().busy === undefined) await ask('gateway.status', {});
}

/** One change at a time: a second press while the first is on its way is none. */
async function change(busy: GatewayState['busy'], work: () => Promise<void>): Promise<void> {
  if (store.getState().busy !== undefined) return;
  store.setState({ busy, error: undefined });
  await work();
  store.setState({ busy: undefined });
}

export const setGatewayOn = (on: boolean): Promise<void> =>
  change(on ? 'on' : 'off', () => ask('gateway.set', { on }));

export const setGatewayAtLogin = (atLogin: boolean): Promise<void> =>
  change('setting', () => ask('gateway.set', { at_login: atLogin }));

/** New keys count from the next start. */
export const restartGateway = (): Promise<void> =>
  change('on', async () => {
    await ask('gateway.set', { on: false });
    if (store.getState().error === undefined) await ask('gateway.set', { on: true });
  });

/** `undefined`: the same model as in the App. */
export const setGatewayModel = (model: string | undefined): Promise<void> =>
  change('setting', async () => {
    const saved = await deaconRequest('config.set', { path: 'gateway.model', value: model ?? null });
    if (saved.ok) await ask('gateway.status', {});
    else store.setState({ error: saved.error.message });
  });

/** How often somebody who is looking gets the news: the terminal may have
 * switched it, or it may have stopped. */
const EVERY_MS = 5000;
let watching = 0;
let timer: ReturnType<typeof setInterval> | undefined;

export function useGateway(): GatewayState {
  useEffect(() => {
    watching += 1;
    void look();
    timer ??= setInterval(() => void look(), EVERY_MS);
    return () => {
      watching -= 1;
      if (watching > 0) return;
      clearInterval(timer);
      timer = undefined;
    };
  }, []);
  return useStore(store, (s) => s);
}
