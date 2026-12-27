// How the page drives the preview frame's virtual clock. The frame's origin
// is opaque (sandbox without same-origin), so messages go to '*' and replies
// are trusted only from the frame's own window (checked where they arrive).
// Pure, so scrubbing is testable without a browser.

export interface SeekMessage {
  readonly regent: 'seek';
  readonly ms: number;
}

export interface Seeker {
  /** Ask for the page at `ms`. One seek is in flight at a time (two at once
   * would interleave inside the page's clock); while it paints, or while the
   * page reloads, only the latest wanted time is remembered. */
  readonly seek: (ms: number) => void;
  /** The frame said it painted (or failed to): go on to the latest wanted time. */
  readonly painted: () => void;
  /** The frame (re)loaded with its clock at 0: show `ms`. */
  readonly ready: (ms: number) => void;
  /** Another project or version: forget everything in flight. */
  readonly reset: () => void;
}

/** `reload` must give the frame a fresh page (and clock), which says `ready`.
 * A page's clock only moves forward: a timeout that toggled a style or a
 * run-once flag is never undone by seeking back. So a time behind the page
 * reloads it and seeks forward from 0, which is what an export does too. */
export function createSeeker(post: (message: SeekMessage) => void, reload: () => void): Seeker {
  let busy = false;
  let reloading = false;
  let wanted: number | undefined;
  let at = 0; // where the page's clock is (or is going): the last time sent
  const send = (ms: number) => {
    busy = true;
    at = ms;
    post({ regent: 'seek', ms });
  };
  const go = (ms: number) => {
    if (ms >= at) return send(ms);
    reloading = true;
    reload();
  };
  const clear = () => {
    busy = false;
    reloading = false;
    wanted = undefined;
    at = 0;
  };
  return {
    seek(ms) {
      if (!Number.isFinite(ms) || ms < 0) return;
      if (busy || reloading) wanted = ms;
      else go(ms);
    },
    painted() {
      if (reloading) return; // a late answer from the page that is going away
      busy = false;
      const next = wanted;
      wanted = undefined;
      if (next !== undefined) go(next);
    },
    ready(ms) {
      clear();
      send(ms);
    },
    reset: clear,
  };
}

/** Where playback is after `dt` ms of real time. A long gap (a hidden tab)
 * counts for at most a second, so play never jumps. */
export function advance(ms: number, dt: number, durationMs: number, loop: boolean): { ms: number; ended: boolean } {
  const next = ms + Math.min(dt, 1000);
  if (next < durationMs) return { ms: next, ended: false };
  return loop ? { ms: next % durationMs, ended: false } : { ms: durationMs, ended: true };
}

export type FrameMessage =
  | { readonly kind: 'ready'; readonly screens: readonly string[] }
  | { readonly kind: 'seeked' }
  | { readonly kind: 'at'; readonly screen: string }
  | { readonly kind: 'error'; readonly message: string };

const MAX_NAME = 60;

/** What the page should show of a frame message. */
export interface FrameEffect {
  readonly screens?: readonly string[];
  /** The screen a prototype's own link led to. */
  readonly screen?: string;
  readonly problem?: string;
}

/** Applies a frame message to the clock. An error counts as the end of the
 * seek it interrupted: if it did not, `busy` stayed true and every later seek
 * was held for good, so one failed paint froze the scrub bar. */
export function applyFrameMessage(message: FrameMessage, seeker: Seeker, ms: number): FrameEffect {
  switch (message.kind) {
    case 'seeked':
      seeker.painted();
      return {};
    case 'at':
      return { screen: message.screen };
    case 'error':
      seeker.painted();
      return { problem: message.message };
    case 'ready':
      // A (re)loaded page starts its clock at 0: move it to the time on screen.
      seeker.ready(ms);
      return { screens: message.screens };
  }
}

/** What the frame posted, or nothing. Its content is a project's own page, so
 * every string is treated as untrusted text: shown, never run. */
export function readFrameMessage(data: unknown): FrameMessage | undefined {
  if (typeof data !== 'object' || data === null) return undefined;
  const d = data as Record<string, unknown>;
  if (d.regent === 'seeked') return { kind: 'seeked' };
  if (d.regent === 'at') return typeof d.screen === 'string' ? { kind: 'at', screen: d.screen.slice(0, MAX_NAME) } : undefined;
  if (d.regent === 'ready') {
    const screens = Array.isArray(d.screens) ? d.screens : [];
    return {
      kind: 'ready',
      screens: screens.filter((s): s is string => typeof s === 'string').map((s) => s.slice(0, MAX_NAME)),
    };
  }
  if (d.regent === 'error' && typeof d.message === 'string') return { kind: 'error', message: d.message.slice(0, 300) };
  return undefined;
}
