import { afterEach, describe, expect, test } from 'bun:test';
import { flipButlerCamera, getButlerCamera, setButlerCamera } from './butlerCamera';
import { type FakeTrack, fakeStorage, rig, store } from './cameraRig';

fakeStorage();
afterEach(() => store.clear());

describe('the remembered camera choice', () => {
  test('defaults to off, so a voice call never lights the camera unasked', () => {
    expect(getButlerCamera()).toBe(false);
  });

  test('persists under regent.butler.camera', () => {
    setButlerCamera(true);
    expect(store.get('regent.butler.camera')).toBe('on');
    expect(getButlerCamera()).toBe(true);
    setButlerCamera(false);
    expect(store.get('regent.butler.camera')).toBe('off');
    expect(getButlerCamera()).toBe(false);
  });

  test('garbage in storage reads as off', () => {
    store.set('regent.butler.camera', 'maybe');
    expect(getButlerCamera()).toBe(false);
  });

  test('a click before the call is attached flips it', () => {
    expect(flipButlerCamera()).toBe(true);
    expect(getButlerCamera()).toBe(true);
    expect(flipButlerCamera()).toBe(false);
    expect(getButlerCamera()).toBe(false);
  });
});

describe('the camera controller', () => {
  test('off stops the video track and the frames, and is remembered', async () => {
    const r = rig(true);
    r.cam.toggle();
    await r.tick();
    expect(r.log).toContain('stop ACER HD User Facing');
    expect(r.log.at(-1)).toBe('stop ACER HD User Facing');
    expect(r.tracks).toHaveLength(0);
    expect(store.get('regent.butler.camera')).toBe('off');
    expect(r.last().state).toBe('off');
    expect(r.posts.at(-1)?.[0]).toBe('off');
    r.cam.dispose();
  });

  test('on adds a track mid-call, starts frames, and is remembered', async () => {
    const r = rig(false);
    expect(r.states()).toEqual(['off']);
    r.cam.toggle();
    await r.tick();
    expect(r.tracks).toHaveLength(1);
    expect(r.log).toEqual(['frames start']);
    expect(store.get('regent.butler.camera')).toBe('on');
    expect(r.posts.at(-1)).toEqual(['on', 'ACER HD User Facing']);
    r.cam.dispose();
  });

  test('a refused camera stays off, says why, and is not remembered as on', async () => {
    const r = rig(false, { refuse: true });
    r.cam.toggle();
    await r.tick();
    expect(r.last()).toMatchObject({ state: 'off', error: 'open', busy: false });
    expect(store.get('regent.butler.camera')).toBeUndefined();
    r.cam.dispose();
  });

  test('the camera is marked busy while the permission prompt is up', async () => {
    const r = rig(false, { hold: true });
    r.cam.toggle();
    await r.tick();
    expect(r.last().busy).toBe(true);
    r.cam.toggle(); // dropped: one open at a time
    r.grant(r.mkTrack('ACER HD User Facing'));
    await r.tick();
    expect(r.last()).toMatchObject({ state: 'on', busy: false });
    r.cam.dispose();
  });

  test('hanging up during the permission prompt releases the camera', async () => {
    const r = rig(false, { hold: true });
    r.cam.toggle();
    await r.tick();
    r.cam.dispose();
    const late = r.mkTrack('ACER HD User Facing');
    const count = r.views.length;
    r.grant(late);
    await r.tick();
    expect(r.log).toContain('stop ACER HD User Facing');
    expect(r.views).toHaveLength(count);
    expect(store.get('regent.butler.camera')).toBeUndefined();
  });

  test('black frames tell the UI and the server which camera is black', () => {
    const r = rig(true);
    r.frame('black');
    expect(r.last()).toMatchObject({ state: 'black', device: 'ACER HD User Facing' });
    expect(r.posts.at(-1)).toEqual(['black', 'ACER HD User Facing']);
    r.cam.dispose();
  });

  test('a camera that stops sending is black with the no-picture cause', () => {
    const r = rig(true);
    r.frame('black', 'nopicture');
    expect(r.last()).toMatchObject({ state: 'black', cause: 'nopicture' });
    r.frame('on');
    expect(r.last()).toMatchObject({ state: 'on' });
    expect(r.last().cause).toBeUndefined();
    r.cam.dispose();
  });

  test('a track that ends turns the camera off with an error and frees it', () => {
    const r = rig(true);
    const track = r.tracks[0] as FakeTrack;
    track.dispatchEvent(new Event('ended'));
    expect(r.last()).toMatchObject({ state: 'off', error: 'lost', device: 'ACER HD User Facing' });
    expect(r.log).toEqual(['frames start', 'frames stop', 'stop ACER HD User Facing']);
    expect(store.get('regent.butler.camera')).toBeUndefined(); // the owner did not turn it off
    r.cam.dispose();
  });

  test('a muted track is black with no picture, and unmuting brings it back', () => {
    const r = rig(true);
    const track = r.tracks[0] as FakeTrack;
    track.dispatchEvent(new Event('mute'));
    expect(r.last()).toMatchObject({ state: 'black', cause: 'nopicture' });
    track.dispatchEvent(new Event('unmute'));
    expect(r.last().state).toBe('on');
    r.cam.dispose();
  });

  test('mute then unmute while frames stay black reports black again (N4)', () => {
    const r = rig(true, { realWatch: true });
    r.blackFrames(3);
    expect(r.last().state).toBe('black');
    const track = r.tracks[0] as FakeTrack;
    track.dispatchEvent(new Event('mute'));
    track.dispatchEvent(new Event('unmute'));
    expect(r.last().state).toBe('on');
    r.blackFrames(3);
    expect(r.last()).toMatchObject({ state: 'black' });
    r.cam.dispose();
  });

  test('a choice made while the call was connecting is applied on attach', async () => {
    const on = rig(false, { wanted: true });
    await on.tick();
    expect(on.tracks).toHaveLength(1);
    expect(on.last().state).toBe('on');
    on.cam.dispose();
    const off = rig(true, { wanted: false });
    expect(off.tracks).toHaveLength(0);
    expect(off.last().state).toBe('off');
    off.cam.dispose();
  });
});
