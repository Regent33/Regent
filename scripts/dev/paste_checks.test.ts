import { expect, test } from 'bun:test';
import { composerOk, messageOk } from './paste_checks';

const tiff = { name: 'scan.tiff', mime: 'image/tiff' };
const png = { name: 'shot.png', mime: 'image/png' };

test('a TIFF passes the composer as a name chip with the note, and fails as a bare name', () => {
  expect(composerOk(tiff, 1.5, { kind: 'name-chip', noPreview: true })).toBe(true);
  expect(composerOk(tiff, 1.5, { kind: 'name-chip' })).toBe(false);
  expect(composerOk(tiff, 1.5, { kind: 'thumb', ratio: 1.5 })).toBe(false);
});

test('a decodable picture needs its thumbnail at the (clamped) shape', () => {
  expect(composerOk(png, 16 / 9, { kind: 'thumb', ratio: 16 / 9 })).toBe(true);
  expect(composerOk(png, 0.25, { kind: 'thumb', ratio: 0.75 })).toBe(true);
  expect(composerOk(png, 1, { kind: 'name-chip' })).toBe(false);
});

test('the message box must not jump: placeholder, first image and final agree', () => {
  const ok = { kind: 'picture', reserved: 1.5, loaded: 1.5, placeholder: 1.5, imageGets: 1 } as const;
  expect(messageOk(tiff, 1.5, ok)).toBe(true);
  expect(messageOk(tiff, 1.5, { ...ok, placeholder: 2 })).toBe(false); // the generic slot, then a jump
  expect(messageOk(tiff, 1.5, { ...ok, imageGets: 2 })).toBe(false);
  expect(messageOk(png, 1.5, { ...ok, imageGets: 1 })).toBe(false); // a decodable one never asks
});

test('a tall picture is allowed to be cropped at the bubble cap, not otherwise', () => {
  const tall = { kind: 'picture', reserved: 1.2, loaded: 1.2, imageGets: 0, height: 320 } as const;
  expect(messageOk(png, 0.25, tall)).toBe(true);
  expect(messageOk(png, 0.25, { ...tall, height: 900 })).toBe(false);
});
