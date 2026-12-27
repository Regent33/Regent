import { describe, expect, test } from 'bun:test';
import { PICTURE_SITES, classifyImageSrc, inFile, isImageName, loadsByItself } from '@/shared/kernel/imageRef';
import tauri from '@/src-tauri/tauri.conf.json';

describe('classifyImageSrc', () => {
  test('data and blob URLs carry their own bytes', () => {
    expect(classifyImageSrc('data:image/png;base64,AAA')).toEqual({
      kind: 'inline',
      path: 'data:image/png;base64,AAA',
    });
    expect(classifyImageSrc('blob:http://tauri.localhost/abc').kind).toBe('inline');
  });

  test('https is remote from the sites Regent finds pictures on, http never is', () => {
    expect(classifyImageSrc('https://upload.wikimedia.org/cat.png').kind).toBe('remote');
    expect(classifyImageSrc('HTTPS://i.ytimg.com/vi/x/hqdefault.jpg').kind).toBe('remote');
    expect(classifyImageSrc('http://example.com/cat.png').kind).toBe('local');
  });

  // An address can carry words out: a page could talk the model into writing
  // one with the chat in it, and it would be asked for without a click.
  test('a picture anywhere else waits for the person', () => {
    for (const src of [
      'https://example.com/cat.png?d=what-you-said',
      'https://upload.wikimedia.org.evil.test/cat.png',
      'https://evil.test/upload.wikimedia.org/cat.png',
      'https://upload.wikimedia.org@evil.test/cat.png',
      'https://evilwikimedia.org/cat.png',
      'https:nonsense',
    ]) {
      expect(classifyImageSrc(src).kind).toBe('elsewhere');
      expect(loadsByItself(src)).toBe(false);
    }
  });

  test("the window's own rule allows the same sites and no others", () => {
    const rule = tauri.app.security.csp.split('; ').find((part) => part.startsWith('img-src '));
    const sites = rule?.split(' ').filter((source) => source.startsWith('https:'));
    expect(sites).toEqual(PICTURE_SITES.map((site) => `https://${site}`));
  });

  test('a Windows drive path is local, not a scheme', () => {
    // `C:` must not read as a URL scheme — schemes are two chars or more.
    expect(classifyImageSrc('C:\\Users\\me\\shot.png')).toEqual({
      kind: 'local',
      path: 'C:\\Users\\me\\shot.png',
    });
    expect(classifyImageSrc('d:/tmp/shot.png').kind).toBe('local');
  });

  test('UNC, POSIX, $REGENT_HOME-relative and bare names are local', () => {
    expect(classifyImageSrc('\\\\host\\share\\shot.png').kind).toBe('local');
    expect(classifyImageSrc('/home/me/.regent/artifacts/a/shot.png').kind).toBe('local');
    expect(classifyImageSrc('$REGENT_HOME/artifacts/a/shot.png').kind).toBe('local');
    expect(classifyImageSrc('shot.png')).toEqual({ kind: 'local', path: 'shot.png' });
  });

  test('file: URLs unwind to the plain path image.get takes', () => {
    expect(classifyImageSrc('file:///C:/Users/me/shot.png')).toEqual({
      kind: 'local',
      path: 'C:/Users/me/shot.png',
    });
    expect(classifyImageSrc('file:///home/me/shot.png').path).toBe('/home/me/shot.png');
    expect(classifyImageSrc('file:/home/me/shot.png').path).toBe('/home/me/shot.png');
    expect(classifyImageSrc('file://host/share/shot.png').path).toBe('host/share/shot.png');
    // Percent-escapes are decoded — a staged name can contain spaces.
    expect(classifyImageSrc('file:///tmp/my%20shot.png').path).toBe('/tmp/my shot.png');
  });

  test('an unloadable scheme falls to local so the deacon refuses it', () => {
    // Never "remote": the page must not be handed `javascript:` or `asset:`.
    expect(classifyImageSrc('javascript:alert(1)').kind).toBe('local');
    expect(classifyImageSrc('asset://localhost/shot.png').kind).toBe('local');
  });

  test('an empty src is local, never a bare render', () => {
    expect(classifyImageSrc('   ')).toEqual({ kind: 'local', path: '' });
  });
});

describe('inFile', () => {
  const seen = (src: string) => inFile(classifyImageSrc(src), 'notes/');

  test('a bare name lies beside the file, a whole path stays one', () => {
    expect(seen('evening.png')).toEqual({ kind: 'local', path: 'notes/evening.png' });
    expect(seen('./img/a.png')).toEqual({ kind: 'local', path: 'notes/img/a.png' });
    for (const whole of ['C:\\Users\\me\\a.png', '/home/me/a.png', '~/a.png']) expect(seen(whole).path).toBe(whole);
  });

  test('no site is asked for a picture by itself', () => {
    expect(seen('https://upload.wikimedia.org/cat.png').kind).toBe('elsewhere');
    expect(seen('https://example.org/cat.png').kind).toBe('elsewhere');
    expect(seen('data:image/png;base64,AAA').kind).toBe('inline');
  });
});

describe('isImageName', () => {
  test('TIFF and AVIF read as pictures, a PDF does not', () => {
    for (const name of ['scan.tif', 'scan.TIFF', 'pic.avif', 'shot.png']) expect(isImageName(name)).toBe(true);
    expect(isImageName('report.pdf')).toBe(false);
  });
});
