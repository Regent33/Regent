'use client';
// The chosen camera for Butler Mode — mirror of mic.ts. Persisted to
// localStorage; openCamera reads it, the Voice settings section writes it. Labels need an active camera permission to be
// non-empty, so the picker enumerates after the first getUserMedia grant.

import { t } from '@/shared/i18n/t';
import { openChosen } from './openChosen';

const KEY = 'regent.camera.deviceId';
const CHOSEN = 'regent:camera-chosen';

export interface CameraDevice {
  readonly deviceId: string;
  readonly label: string;
}

/** The saved camera deviceId, or undefined = system default. */
export function getCameraDeviceId(): string | undefined {
  if (typeof localStorage === 'undefined') return undefined;
  const v = localStorage.getItem(KEY);
  return v === null || v === '' ? undefined : v;
}

/** Persist the pick; empty string clears it back to the system default. */
export function setCameraDeviceId(deviceId: string): void {
  if (typeof localStorage === 'undefined') return;
  if (deviceId === '') localStorage.removeItem(KEY);
  else localStorage.setItem(KEY, deviceId);
  if (typeof window !== 'undefined') window.dispatchEvent(new Event(CHOSEN));
}

/** Runs when another camera is chosen, in this window or another one (the
 * browser tells only the OTHER windows about a saved change). A camera that
 * was already on kept its old device until it was turned off and on (owner,
 * 2026-12-22). Returns the cleanup. */
export function onCameraChosen(run: () => void): () => void {
  if (typeof window === 'undefined') return () => {};
  const elsewhere = (e: Event) => {
    if ((e as StorageEvent).key === KEY) run();
  };
  window.addEventListener(CHOSEN, run);
  window.addEventListener('storage', elsewhere);
  return () => {
    window.removeEventListener(CHOSEN, run);
    window.removeEventListener('storage', elsewhere);
  };
}

/** List video input devices. Labels are blank until a camera permission
 * exists, so callers should enumerate after a getUserMedia grant. */
export async function enumerateCameras(): Promise<readonly CameraDevice[]> {
  if (typeof navigator === 'undefined' || navigator.mediaDevices === undefined) return [];
  try {
    const devices = await navigator.mediaDevices.enumerateDevices();
    return devices
      .filter((d) => d.kind === 'videoinput')
      .map((d, i) => ({ deviceId: d.deviceId, label: d.label || t().media.unnamed.camera(i + 1) }));
  } catch {
    return [];
  }
}

// ponytail: known names, not a capability check (the browser reports none). A
// camera missing here is still one click away in Settings.
const VIRTUAL =
  /virtual|iriun|droidcam|\bobs\b|manycam|epoccam|\bcamo\b|\bndi\b|snap camera|xsplit|mmhmm|ivcam/i;
const INFRARED = /\bIR\b|infrared/i;

/** The camera to use when nothing was chosen and the system's default is a
 * phone or virtual one, which sends black until its app is connected.
 * Undefined: keep the system's default. */
export function realCamera(cameras: readonly CameraDevice[]): CameraDevice | undefined {
  if (!cameras[0] || !VIRTUAL.test(cameras[0].label)) return undefined;
  return cameras.find((c) => !VIRTUAL.test(c.label) && !INFRARED.test(c.label));
}

/** Small frame: it only feeds the agent's camera_capture tool as a JPEG. */
const FRAME: MediaTrackConstraints = { width: { ideal: 640 } };

/** Opens the chosen camera; with none chosen, or that one unplugged, the
 * system's default unless `realCamera` knows better. */
export async function openCamera(): Promise<MediaStream> {
  const chosen = await openChosen('video', FRAME, getCameraDeviceId());
  if (chosen) return chosen;
  let cameras = await enumerateCameras();
  if (cameras[0]?.deviceId === '') {
    // Names are hidden until access is given: ask, then choose. Only the first
    // use ever; the App keeps the permission.
    const asked = await navigator.mediaDevices.getUserMedia({ video: FRAME });
    for (const track of asked.getTracks()) track.stop();
    cameras = await enumerateCameras();
  }
  const real = await openChosen('video', FRAME, realCamera(cameras)?.deviceId);
  return real ?? navigator.mediaDevices.getUserMedia({ video: FRAME });
}
