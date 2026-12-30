import { expect, test } from 'bun:test';
import { fitPercent, fitScale, posterUrl, previewSandbox, previewUrl } from './preview';

test('the preview is scaled to fit its box, never enlarged past its own size', () => {
  expect(fitScale(960, 540, 1920, 1080)).toBe(0.5);
  expect(fitScale(960, 1000, 1920, 1080)).toBe(0.5); // width is the limit
  expect(fitScale(2000, 270, 1920, 1080)).toBe(0.25); // height is the limit
  expect(fitScale(4000, 3000, 1920, 1080)).toBe(1); // already fits: not blown up
  for (const bad of [[0, 100], [100, 0], [Number.NaN, 5]]) expect(fitScale(bad[0], bad[1], 10, 10)).toBe(1);
  expect(fitScale(100, 100, 0, 0)).toBe(1);
});

test('the preview iframe is sandboxed without same-origin', () => {
  // Scripts run, and nothing else is granted: no same-origin (so no Tauri IPC
  // and no reach into the app), no top navigation, no popups. Only a prototype
  // may use its forms.
  expect(previewSandbox('motion')).toBe('allow-scripts');
  expect(previewSandbox('mockup')).toBe('allow-scripts');
  expect(previewSandbox('prototype')).toBe('allow-scripts allow-forms');
});

test('the preview url names one project and asks for the clock', () => {
  expect(previewUrl('logo-sting', true)).toBe('http://regent-create.localhost/logo-sting/index.html?clock=1');
  expect(previewUrl('logo-sting', false)).toBe('regent-create://localhost/logo-sting/index.html?clock=1');
});

test('the poster is a picture on the same address, tied to the version so an edit shows', () => {
  expect(posterUrl('logo-sting', 3, true)).toBe('http://regent-create.localhost/logo-sting/poster.png?v=3');
  expect(posterUrl('logo-sting', 3, false)).toBe('regent-create://localhost/logo-sting/poster.png?v=3');
});

test('a name that is not a project slug never becomes a url', () => {
  for (const bad of ['', '../x', 'a/b', 'A', 'a b', 'x'.repeat(49), '%2e%2e']) {
    for (const make of [() => previewUrl(bad, true), () => posterUrl(bad, 1, true)]) {
      let thrown = false;
      try {
        make();
      } catch {
        thrown = true;
      }
      expect(thrown).toBe(true);
    }
  }
});

test('the fit chip says how much of its own size the frame shows', () => {
  expect(fitPercent(0.4237)).toBe(42);
  expect(fitPercent(1)).toBe(100);
  expect(fitPercent(0.004)).toBe(1); // never "0%": the frame is there
});
