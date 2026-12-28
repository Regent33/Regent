// A chosen device is the one that opens; when it is unplugged the system's
// default takes over instead of the call failing as "denied".
import { afterEach, beforeEach, expect, test } from 'bun:test';
import { openCamera, realCamera } from './camera';
import { openMic } from './mic';

const store = new Map<string, string>();
(globalThis as { localStorage?: unknown }).localStorage = {
  getItem: (k: string) => store.get(k) ?? null,
  setItem: (k: string, v: string) => void store.set(k, v),
  removeItem: (k: string) => void store.delete(k),
};

/** A browser with these cameras. Like the App's, it opens the first device
 * unless one is asked for by `exact`, and hides names until access is given. */
let cameras: Array<[id: string, label: string]> = [];
let allowed = true;
let failure: string | undefined;
let log: string[] = [];
const media = {
  getSupportedConstraints: () => ({}),
  enumerateDevices: async () =>
    (allowed ? cameras : [['', '']]).map(([deviceId, label]) => ({ kind: 'videoinput', deviceId, label })),
  getUserMedia: async ({ audio, video }: MediaStreamConstraints) => {
    const id = ((audio ?? video) as MediaTrackConstraints).deviceId as { exact?: string } | undefined;
    if (failure) throw new DOMException('', failure);
    const known = audio ? ['mic-1'] : cameras.map((c) => c[0]);
    if (id?.exact && !known.includes(id.exact)) throw new DOMException('', 'OverconstrainedError');
    allowed = true;
    const opened = id?.exact ?? (audio ? 'default mic' : cameras[0]?.[0]);
    log.push(`open ${opened}`);
    return { opened, getTracks: () => [{ stop: () => void log.push(`stop ${opened}`) }] };
  },
};
const before = Object.getOwnPropertyDescriptor(globalThis.navigator, 'mediaDevices');
const opened = async (stream: Promise<MediaStream>) => ((await stream) as unknown as { opened: string }).opened;

beforeEach(() => {
  cameras = [['iriun', 'Iriun Webcam'], ['acer', 'ACER HD User Facing']];
  allowed = true;
  failure = undefined;
  log = [];
  Object.defineProperty(navigator, 'mediaDevices', { value: media, configurable: true });
});
afterEach(() => {
  store.clear();
  if (before) Object.defineProperty(navigator, 'mediaDevices', before);
  else delete (navigator as { mediaDevices?: unknown }).mediaDevices;
});

// 2026-12-22: asked for as `ideal`, WebView2 opened the first camera whatever
// was chosen, so the choice in Settings did nothing.
test('the chosen microphone and camera are the ones that open', async () => {
  store.set('regent.mic.deviceId', 'mic-1');
  store.set('regent.camera.deviceId', 'acer');
  expect(await opened(openMic())).toBe('mic-1');
  expect(await opened(openCamera())).toBe('acer');
  store.set('regent.camera.deviceId', 'iriun'); // chosen on purpose, phone or not
  expect(await opened(openCamera())).toBe('iriun');
});

test('an unplugged choice falls back; a busy or blocked one is reported', async () => {
  store.set('regent.mic.deviceId', 'gone');
  store.set('regent.camera.deviceId', 'gone');
  expect(await opened(openMic())).toBe('default mic');
  expect(await opened(openCamera())).toBe('acer');
  for (failure of ['NotReadableError', 'NotAllowedError']) {
    expect(await openMic().catch((e: Error) => e.name)).toBe(failure);
    expect(await openCamera().catch((e: Error) => e.name)).toBe(failure);
  }
});

// Owner, 2026-12-22: Windows' default camera was Iriun's virtual one, sending
// black while the laptop's own camera sat unused.
test('with nothing chosen, a real camera is used before a phone or virtual one', () => {
  const cam = (label: string) => ({ deviceId: label, label });
  const acer = cam('ACER HD User Facing (0408:4035)');
  expect(realCamera([cam('Iriun Webcam'), acer])).toBe(acer);
  expect(realCamera([cam('OBS Virtual Camera'), cam('DroidCam Source 3'), acer])).toBe(acer);
  expect(realCamera([cam('Iriun Webcam'), cam('Integrated IR Camera'), acer])).toBe(acer);
  // Nothing to correct: the system's own default stands.
  expect(realCamera([acer, cam('Iriun Webcam')])).toBeUndefined();
  expect(realCamera([cam('Iriun Webcam')])).toBeUndefined();
  expect(realCamera([cam('Camera 1'), cam('Camera 2')])).toBeUndefined();
  expect(realCamera([])).toBeUndefined();
});

test('the first camera ever used is not a phone one either: names are hidden until access is given', async () => {
  allowed = false;
  expect(await opened(openCamera())).toBe('acer');
  expect(log).toEqual(['open iriun', 'stop iriun', 'open acer']);
  log = [];
  await openCamera();
  expect(log).toEqual(['open acer']); // asked once, not at every start
});
