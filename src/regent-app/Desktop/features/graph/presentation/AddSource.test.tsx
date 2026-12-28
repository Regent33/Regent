// Adding to the Library costs model tokens, so the form must say what and how
// much before it offers "Add it", and offer nothing to press while it works.
import { describe, expect, test } from 'bun:test';
import { renderToStaticMarkup } from 'react-dom/server';
import type { AddStep } from '@/features/graph/viewmodels/useAddSource';
import { AddSource } from './AddSource';

const draw = (step: AddStep, open = false) => {
  const nothing = () => {};
  const add = { step, dragging: false, check: nothing, choose: nothing, confirm: nothing, cancel: nothing };
  return renderToStaticMarkup(<AddSource add={add} open={open} />);
};
const price = { name: 'tides.pdf', bytes: 2048, reads: 900, writes: 5000, model: 'maker/model' };

describe('AddSource', () => {
  test('is one quiet button beside the map, and a field on an empty Library', () => {
    expect(draw({ at: 'ask' })).not.toContain('<input');
    expect(draw({ at: 'ask' }, true)).toContain('<input');
  });

  test('says the model and the most it writes before the yes', () => {
    const html = draw({ at: 'offer', from: 'tides.pdf', price });
    for (const part of ['tides.pdf, 2 KB', 'maker/model', '900', '5,000', 'Add it', 'Cancel']) expect(html).toContain(part);
  });

  test('cannot be pressed twice while the pages are written', () => {
    const html = draw({ at: 'adding', name: 'tides.pdf' });
    expect(html).toContain('tides.pdf');
    expect(html).not.toContain('<button');
  });

  test('shows why it failed, with the field to try again', () => {
    const html = draw({ at: 'ask', error: 'That file is empty.' });
    expect(html).toContain('That file is empty.');
    expect(html).toContain('<input');
  });
});
