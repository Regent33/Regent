// Keeps "Hey Regent" listening exactly while it may (see domain/wakeRules).
// Off, it does nothing at all: no microphone, no timer.
import { invoke } from '@tauri-apps/api/core';
import type { Asked } from '@/features/companion/data/wakeFrames';
import { type Ear, openEar, wakeEngine } from '@/features/companion/data/wakeMic';
import { mayListen } from '@/features/companion/domain/wakeRules';
import { type AnywhereStatus, tryReadAnywhere, watchAnywhere } from '@/shared/infrastructure/voice/anywhere';
import { watchOpenMics } from '@/shared/infrastructure/voice/openMics';

/** After a conversation, or when something is missing: long enough for the
 * end of Regent's last word to leave the room. */
const RETRY_MS = 2500;
/** While it listens it looks at the setting this often: the CLI may turn it off. */
const SETTING_MS = 10_000;

export interface WakeWatch {
  /** Regent anywhere opened (true) or closed. */
  readonly inCall: (on: boolean) => void;
  /** What was asked after the phrase; null when it was nothing, or called off. */
  readonly request: () => Promise<Asked | null>;
  readonly level: () => number | undefined;
  /** Esc, or the page going away: the microphone closes now. */
  readonly drop: () => void;
  readonly stop: () => void;
}

const shell = (command: string) => invoke<boolean>(command).catch(() => false);
const real = {
  read: tryReadAnywhere,
  watch: watchAnywhere,
  mics: watchOpenMics,
  /** This copy of Regent has the keys (older shells don't know, so: no). */
  mayWake: () => shell('companion_can_wake'),
  engine: wakeEngine,
  ear: openEar,
  open: () => shell('companion_wake'),
};

export function wakeWatch(deps: typeof real = real): WakeWatch {
  let saved: AnywhereStatus | null = null;
  let busy = false;
  let ear: Ear | null = null;
  let turn = 0;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let over = false;
  /** The phrase was heard, and the question is still to come. */
  let asking: ((asked: Asked | null) => void) | null = null;
  /** What that comes to: the pill may ask after they stopped. */
  let asked: Promise<Asked | null> = Promise.resolve(null);

  const close = (heard: Asked | null = null) => {
    turn += 1;
    ear?.stop();
    ear = null;
    asking?.(heard);
    asking = null;
  };
  const later = (ms: number) => {
    clearTimeout(timer);
    timer = setTimeout(() => void refresh(), ms);
  };
  const end = (heard: Asked | null) => {
    close(heard);
    later(RETRY_MS);
  };
  /** One ear's news. An answer that comes after it closed is nobody's. */
  const events = (mine: number) => {
    const still = (act: () => void) => () => { if (mine === turn) act(); };
    return {
      wake: still(() => {
        asked = new Promise((resolve) => { asking = resolve; });
        void deps.open().then((opened) => { if (!opened && mine === turn) end(null); });
      }),
      request: (heard: Asked) => still(() => end(heard))(),
      over: still(() => end(null)),
      trouble: still(() => end(null)),
    };
  };
  const sync = async () => {
    clearTimeout(timer);
    if (over || !mayListen(saved, busy)) {
      // Turned off, it closes even while they are still talking to it.
      if (!asking || over || !mayListen(saved, false)) close();
      return;
    }
    if (ear) return later(SETTING_MS);
    const mine = ++turn;
    const taken = await mics.any();
    const ready = !taken && (await deps.mayWake()) && (await deps.engine());
    if (mine !== turn) return;
    if (!ready) return later(taken ? RETRY_MS : SETTING_MS);
    const opened = await deps.ear(events(mine), () => { if (mine === turn) end(null); }).catch(() => null);
    if (mine !== turn) return opened?.stop();
    ear = opened;
    later(SETTING_MS);
  };
  const refresh = async () => {
    saved = (await deps.read()) ?? saved;
    await sync();
  };
  const mics = deps.mics(() => {
    if (asking || !mayListen(saved, busy)) return;
    close();
    later(RETRY_MS);
  });
  const unwatch = deps.watch((next) => {
    saved = next;
    void sync();
  });
  // The engine may still be starting: ask until it has answered once.
  const first = async () => {
    await refresh();
    if (saved === null && !over) timer = setTimeout(() => void first(), SETTING_MS);
  };
  void first();
  return {
    inCall: (on) => {
      busy = on;
      if (on) {
        if (!asking) close();
        return;
      }
      if (mayListen(saved, false)) later(RETRY_MS);
    },
    request: () => asked,
    level: () => ear?.level(),
    drop: () => {
      if (asking) close();
    },
    stop: () => {
      over = true;
      close();
      clearTimeout(timer);
      mics.stop();
      unwatch();
    },
  };
}
