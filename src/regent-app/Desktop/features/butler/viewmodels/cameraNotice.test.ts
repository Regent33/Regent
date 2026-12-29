import { describe, expect, test } from 'bun:test';
import { en } from '@/shared/i18n/en';
import { cameraNotice } from './cameraNotice';
import type { CameraView } from './useCameraControl';

const copy = en.butler;
const view = (patch: Partial<CameraView>): CameraView => ({
  state: 'off',
  device: 'ACER HD User Facing',
  busy: false,
  ...patch,
});

describe('cameraNotice', () => {
  test('a camera that is simply on or off says nothing', () => {
    expect(cameraNotice(view({}), copy)).toBeUndefined();
    expect(cameraNotice(view({ state: 'on' }), copy)).toBeUndefined();
  });

  test('a camera that would not open names itself and the likely reason', () => {
    expect(cameraNotice(view({ error: 'open' }), copy)).toBe(
      "Couldn't open ACER HD User Facing. Another app may be using it.",
    );
  });

  test('black does not accuse a working camera of being broken', () => {
    expect(cameraNotice(view({ state: 'black' }), copy)).toBe(
      'ACER HD User Facing is sending a black picture. Is it covered, or too dark?',
    );
  });

  test('no picture at all and a lost camera have their own sentences', () => {
    expect(cameraNotice(view({ state: 'black', cause: 'nopicture' }), copy)).toContain(
      "isn't sending a picture",
    );
    expect(cameraNotice(view({ error: 'lost' }), copy)).toContain('stopped');
  });

  test('an unnamed camera is still a sentence', () => {
    expect(cameraNotice(view({ device: '', error: 'open' }), copy)).toContain(
      "Couldn't open your camera",
    );
  });
});
