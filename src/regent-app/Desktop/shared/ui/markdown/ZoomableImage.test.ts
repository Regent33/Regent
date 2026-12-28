// The picture slot must be the picture's own shape BEFORE any pixel arrives,
// or the transcript jumps when it lands. Server-rendered markup is enough to
// read the box: it is exactly what the first client render paints.
import { describe, expect, test } from 'bun:test';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { ZoomableImage } from '@/shared/ui/markdown/ZoomableImage';

const render = (props: Parameters<typeof ZoomableImage>[0]) =>
  renderToStaticMarkup(createElement(ZoomableImage, props));

describe('ZoomableImage', () => {
  test('with aspect, the loading slot takes the image ratio', () => {
    const html = render({ src: '', status: 'loading', aspect: { width: 1920, height: 1080 } });
    expect(html).toContain('aspect-ratio:1920 / 1080');
    // Not the fixed generic box any more.
    expect(html).not.toContain('h-40');
  });

  test('without aspect, the slot is the generic placeholder as before', () => {
    const html = render({ src: '', status: 'loading' });
    expect(html).toContain('h-40');
    expect(html).not.toContain('aspect-ratio');
  });

  test('with aspect, the picture reserves its box before it decodes', () => {
    const html = render({ src: 'blob:x', alt: 'shot', aspect: { width: 1080, height: 1920 } });
    expect(html).toContain('width="1080"');
    expect(html).toContain('height="1920"');
    expect(html).toContain('alt="shot"');
  });

  test('the loading pulse stops for reduced motion', () => {
    const html = render({ src: '', status: 'loading' });
    expect(html).toContain('motion-safe:animate-pulse');
    expect(html).not.toMatch(/(^|\s|")animate-pulse/);
  });
});

describe('ZoomableImage in a user bubble (capped)', () => {
  const tall = { width: 400, height: 1600 };

  test('a tall picture is cropped to 320 px, in the slot and once loaded', () => {
    const slot = render({ src: '', status: 'loading', aspect: tall, capped: true });
    expect(slot).toContain('max-h-80');
    const img = render({ src: 'blob:x', aspect: tall, capped: true });
    expect(img).toContain('max-h-80');
    expect(img).toContain('object-cover');
    expect(img).not.toContain('object-contain');
  });

  test('model output is never cropped', () => {
    const img = render({ src: 'blob:x', aspect: tall });
    expect(img).toContain('object-contain');
    expect(img).not.toContain('max-h-80');
  });
});
