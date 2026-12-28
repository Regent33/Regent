// Choosing a camera: in Butler's menu, in Settings, or in the other window.
import { afterEach, describe, expect, test } from 'bun:test';
import { setCameraDeviceId } from '@/shared/infrastructure/camera';
import { getButlerCamera, setButlerCamera } from './butlerCamera';
import { fakeStorage, rig, store } from './cameraRig';

fakeStorage();
afterEach(() => store.clear());

describe('choosing a camera', () => {
  test('picking another camera swaps the live track and remembers the device', async () => {
    const r = rig(true);
    setCameraDeviceId('cam-2');
    await r.tick();
    expect(store.get('regent.camera.deviceId')).toBe('cam-2');
    expect(r.log).toEqual(['frames start', 'frames stop', 'stop ACER HD User Facing', 'frames start']);
    expect(r.last().state).toBe('on');
    r.cam.dispose();
  });

  // Owner, 2026-12-22: they chose the ACER camera in Settings and the pill went
  // on showing Iriun's black picture until its camera was turned off and on.
  test('a camera chosen in Settings, here or in the other window, swaps the live one', async () => {
    for (const choose of [
      () => setCameraDeviceId('cam-2'),
      () => window.dispatchEvent(Object.assign(new Event('storage'), { key: 'regent.camera.deviceId' })),
    ]) {
      const r = rig(true);
      choose();
      await r.tick();
      expect(r.log).toEqual(['frames start', 'frames stop', 'stop ACER HD User Facing', 'frames start']);
      expect(r.last().state).toBe('on');
      r.cam.dispose();
      choose();
      await r.tick();
      expect(r.tracks).toHaveLength(0); // a call that ended opens nothing
    }
  });

  test('a camera chosen while another is opening is opened next, and one that is off stays off', async () => {
    const r = rig(false, { hold: true });
    r.cam.toggle();
    setCameraDeviceId('cam-2');
    r.tracks.push(r.mkTrack('Iriun Webcam'));
    r.grant(r.tracks[0]);
    await r.tick();
    expect(r.log).toEqual(['frames start', 'frames stop', 'stop Iriun Webcam']);
    expect(r.last().busy).toBe(true);
    r.cam.dispose();
    const off = rig(false);
    setCameraDeviceId('cam-3');
    await off.tick();
    expect(off.last().state).toBe('off');
    off.cam.dispose();
  });

  test('a pick that fails says so and does not remember the camera as off', async () => {
    const r = rig(true, { refuse: true });
    setButlerCamera(true);
    setCameraDeviceId('cam-2');
    await r.tick();
    expect(r.last()).toMatchObject({ state: 'off', error: 'open' });
    expect(getButlerCamera()).toBe(true);
    r.cam.dispose();
  });

  test('picking after a failed open tries the new camera', async () => {
    const r = rig(false, { refuse: true });
    r.cam.toggle();
    await r.tick();
    setCameraDeviceId('cam-2');
    await r.tick();
    expect(r.log).toEqual([]); // the refusal repeats; it was tried, not skipped
    expect(r.last()).toMatchObject({ state: 'off', error: 'open' });
    r.cam.dispose();
  });
});
