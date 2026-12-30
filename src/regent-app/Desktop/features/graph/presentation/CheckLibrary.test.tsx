// The check is free until someone asks the model: its price and a yes come
// first, and nothing can be pressed twice while it works.
import { describe, expect, test } from 'bun:test';
import { renderToStaticMarkup } from 'react-dom/server';
import type { CheckState } from '@/features/graph/viewmodels/useLibraryCheck';
import { CheckLibrary } from './CheckLibrary';

const nothing = () => {};
const draw = (state: CheckState) =>
  renderToStaticMarkup(
    <CheckLibrary check={{ ...state, toggle: nothing, price: nothing, compare: nothing, cancel: nothing }} onOpen={nothing} />,
  );
const buttons = (html: string) => [...html.matchAll(/<button[^>]*>(.*?)<\/button>/g)].map(([, inside]) => inside.replace(/<[^>]*>/g, '').trim());
const broken = { pages: ['Cebu'], text: 'Links to "Gone", a page that doesn\'t exist.' };
const cost = { model: 'maker/model', reads: 1600, writes: 16000 };

describe('CheckLibrary', () => {
  test('is one quiet button until it is pressed', () => {
    expect(buttons(draw({ open: false }))).toEqual(['Check']);
  });

  test('lists every finding with its pages to open', () => {
    const lost = { pages: ['Ferry', 'Tides'], text: 'The source is gone.' };
    const html = draw({ open: true, findings: [broken, lost] });
    expect(buttons(html)).toEqual(['Check', 'Cebu', 'Ferry', 'Tides', 'Find contradictions']);
    expect(html).toContain('a page that doesn');
    expect(html).toContain('2 things to look at');
  });

  test('says so when there is nothing to tidy up', () => {
    expect(draw({ open: true, findings: [] })).toContain('No broken links');
  });

  test('names the model and the most it writes before the yes', () => {
    const html = draw({ open: true, findings: [], cost });
    for (const part of ['maker/model', '1,600', '16,000', 'Nothing has been sent']) expect(html).toContain(part);
    expect(buttons(html)).toEqual(['Check', 'Compare the pages', 'Cancel']);
  });

  test('cannot be asked twice while the model compares', () => {
    const html = draw({ open: true, findings: [broken], busy: 'comparing' });
    expect(buttons(html)).toEqual(['Check', 'Cebu']);
    expect(html).toContain('a few minutes');
  });

  test('puts what the model found first, and offers it only once', () => {
    const newer = { pages: ['Ferry'], text: 'The time changed.' };
    expect(buttons(draw({ open: true, findings: [broken], conflicts: [newer] }))).toEqual(['Check', 'Ferry', 'Cebu']);
    expect(draw({ open: true, findings: [], conflicts: [] })).toContain('The model found no contradictions');
  });

  test('shows why it failed and keeps what it found', () => {
    const html = draw({ open: true, findings: [broken], error: 'No credit left.' });
    expect(html).toContain('No credit left.');
    expect(buttons(html)).toEqual(['Check', 'Cebu', 'Find contradictions']);
  });
});
