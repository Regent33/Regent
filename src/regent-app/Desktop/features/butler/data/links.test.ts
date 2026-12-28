import { describe, expect, test } from 'bun:test';
import { extractLinks, toMedia } from './links';

const uid = '775d6629622740de8a5ed61a959c7506';
const media = (kind: string, url: string) => toMedia({ kind, url, title: 'T', source: 'S' });

describe('toMedia', () => {
  test('a picture, GIF, video and 3D model each get a card of the right kind', () => {
    expect(media('image', 'https://thumb.wikimedia.org/a.jpg')).toEqual({
      id: 'https://thumb.wikimedia.org/a.jpg',
      kind: 'image',
      url: 'https://thumb.wikimedia.org/a.jpg',
      title: 'T',
      host: 'S',
    });
    expect(media('gif', 'https://upload.wikimedia.org/a.gif')?.kind).toBe('image');
    expect(media('video', 'https://www.youtube.com/watch?v=bPhhYhN0FAc')?.kind).toBe('video');
    expect(media('model', `https://sketchfab.com/models/${uid}/embed`)?.kind).toBe('model');
  });

  test('a player only ever opens on its own site, and nothing opens off the web', () => {
    expect(media('video', 'https://evil.test/watch?v=bPhhYhN0FAc')).toBeNull();
    expect(media('model', `https://sketchfab.com.evil.test/models/${uid}/embed`)).toBeNull();
    expect(media('model', 'https://www.youtube.com/watch?v=bPhhYhN0FAc')).toBeNull();
    expect(media('image', 'file:///C:/private.png')).toBeNull();
    expect(media('image', 'http://127.0.0.1:8000/x.png')).toBeNull();
    for (const junk of [undefined, null, 'x', {}, { kind: 'image' }]) expect(toMedia(junk)).toBeNull();
  });
});

test('every shape of YouTube link in a reply is a video', () => {
  for (const url of ['https://youtu.be/bPhhYhN0FAc', 'https://www.youtube.com/shorts/bPhhYhN0FAc']) {
    expect(extractLinks(`Here: ${url}`)[0].youtubeId).toBe('bPhhYhN0FAc');
  }
});
