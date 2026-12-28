// Butler's camera button, as a controller over the call's one MediaStream:
// off = no video track at all (the light goes out, no frames), on = the track
// is added mid-call. The audio track and the call are never touched. The
// choice is remembered between calls, and defaults to off.
//
// The state is also told to the voice server (`/call/camera`, on every change
// and as a heartbeat) so camera_capture can say "off" or "only sending black"
// instead of describing a black picture as a dark room.
import { cameraTransport } from './cameraTransport';
import { onCameraChosen } from '@/shared/infrastructure/camera';
import { addCameraTrack } from '@/features/butler/data/butlerSetup';
import { type FrameState, startCameraFrames } from '@/features/butler/data/cameraFrames';
import type { BlackCause } from '@/features/butler/domain/frameCheck';

export type CameraUi = 'off' | 'on' | 'black';

/** What the call bar shows. `error` is why the camera is off against the
 * owner's wish: it would not open, or it stopped mid-call. */
export interface CameraSnapshot {
  readonly state: CameraUi;
  readonly device: string;
  readonly cause?: BlackCause | undefined;
  readonly error?: 'open' | 'lost' | undefined;
  /** The camera is being opened (the OS permission prompt may be up). */
  readonly busy: boolean;
}

const KEY = 'regent.butler.camera';
/** Well inside the 10 s the tool allows a status before ignoring it. */
const BEAT_MS = 5000;

export function getButlerCamera(): boolean {
  try {
    return localStorage.getItem(KEY) === 'on';
  } catch {
    return false;
  }
}

export function setButlerCamera(on: boolean): void {
  try {
    localStorage.setItem(KEY, on ? 'on' : 'off');
  } catch {
    // storage unavailable — the choice just isn't remembered
  }
}

/** The button before the call is attached: it flips the remembered choice. */
export function flipButlerCamera(): boolean {
  const next = !getButlerCamera();
  setButlerCamera(next);
  return next;
}

function callCamera(): Deps {
  const sender = cameraTransport();
  return {
    post: sender.status,
    add: addCameraTrack,
    frames: (track, report) => startCameraFrames(track, report, sender.frame),
  };
}

export interface ButlerCamera {
  readonly toggle: () => void;
  readonly dispose: () => void;
}

interface Deps {
  post: (state: CameraUi, device: string) => Promise<void>;
  add: typeof addCameraTrack;
  frames: typeof startCameraFrames;
}

/**
 * `wanted` is the remembered choice as it stands when the call is attached: a
 * click made while the call was still connecting may have changed it since the
 * stream was opened, and the camera follows it.
 */
export function createButlerCamera(
  stream: MediaStream,
  onChange: (view: CameraSnapshot) => void,
  { post, add, frames }: Deps = callCamera(),
  wanted?: boolean,
  remember: (on: boolean) => void = setButlerCamera,
): ButlerCamera {
  let track: MediaStreamTrack | undefined = stream.getVideoTracks()[0];
  let lastLabel = track?.label ?? '';
  let stopFrames = () => {};
  let unlisten = () => {};
  let view: CameraSnapshot = { state: 'off', device: lastLabel, busy: false };
  let working = false;
  let disposed = false;

  const device = () => track?.label ?? '';
  const show = (next: CameraSnapshot) => {
    view = next;
    onChange(next);
  };
  const publish = (state: CameraUi, extra: Pick<CameraSnapshot, 'cause' | 'error'> = {}) => {
    lastLabel = device() || lastLabel;
    show({ state, device: lastLabel, busy: false, ...extra });
    void post(state, device());
  };
  const release = () => {
    stopFrames();
    stopFrames = () => {};
    unlisten();
    unlisten = () => {};
    if (track) {
      track.stop();
      stream.removeTrack(track);
      track = undefined;
    }
  };
  /** A track that ends is a camera that was unplugged or taken; a muted one
   * sends nothing. Either way the call must not go on saying "on". */
  const watch = (t: MediaStreamTrack) => {
    const ended = () => {
      if (track !== t) return;
      release();
      publish('off', { error: 'lost' });
    };
    const mute = () => publish('black', { cause: 'nopicture' });
    const unmute = () => {
      if (view.cause !== 'nopicture') return;
      // A fresh watch: one that had already reported black would stay silent
      // about a camera that is still sending black.
      stopFrames();
      stopFrames = frames(t, onFrames);
      publish('on');
    };
    t.addEventListener('ended', ended);
    t.addEventListener('mute', mute);
    t.addEventListener('unmute', unmute);
    return () => {
      t.removeEventListener('ended', ended);
      t.removeEventListener('mute', mute);
      t.removeEventListener('unmute', unmute);
    };
  };
  const onFrames: FrameState = (s, cause) => publish(s, cause ? { cause } : {});
  const run = () => {
    if (!track) return;
    stopFrames = frames(track, onFrames);
    unlisten = watch(track);
  };
  /** True once the camera is on; false when it was refused (or the call ended). */
  const turnOn = async (): Promise<boolean> => {
    // Trying again clears the last complaint (cause and error) until it is known.
    show({ state: view.state, device: view.device, busy: true });
    const added = await add(stream);
    if (disposed) added?.stop();
    if (disposed) return false;
    if (!added) {
      publish('off', { error: 'open' });
      return false;
    }
    track = added;
    remember(true);
    run();
    publish('on');
    return true;
  };
  const turnOff = () => {
    release();
    remember(false);
    publish('off');
  };
  const guarded = (job: () => Promise<void>) => {
    if (working) return;
    working = true;
    void job().finally(() => {
      working = false;
      if (chosen) swap();
    });
  };
  /** Another camera was chosen: use it now if this one is on, or failed. One
   * chosen while a camera is still opening waits for that to finish. */
  let chosen = false;
  const swap = () => {
    chosen = working;
    guarded(async () => {
      if (disposed || (view.state === 'off' && !view.error)) return;
      release();
      // A camera that will not open is said so; the owner's choice stays.
      await turnOn();
    });
  };

  run();
  publish(track ? 'on' : 'off');
  const beat = setInterval(() => void post(view.state, device()), BEAT_MS);
  if (wanted === true && !track) guarded(async () => void (await turnOn()));
  if (wanted === false && track) turnOff();
  const forget = onCameraChosen(swap);

  return {
    toggle: () =>
      guarded(async () => {
        if (view.state === 'off') await turnOn();
        else turnOff();
      }),
    dispose: () => {
      if (disposed) return;
      disposed = true;
      forget();
      clearInterval(beat);
      release();
      void post('off', '');
    },
  };
}
