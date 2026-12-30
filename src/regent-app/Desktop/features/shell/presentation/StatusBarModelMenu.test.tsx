import { expect, test } from 'bun:test';
import { renderToStaticMarkup } from 'react-dom/server';
import type { ModelMenuState } from '@/features/shell/viewmodels/useModelMenu';
import { StatusBarModelMenu } from './StatusBarModelMenu';

const nothing = () => {};
const draw = (over: Partial<ModelMenuState>) =>
  renderToStaticMarkup(
    <StatusBarModelMenu
      label="model"
      menu={{ open: true, toggle: nothing, close: nothing, items: [], loading: false, empty: false, select: nothing, ...over }}
    />,
  );

test('a model menu with nothing in it says what is missing and how to get it', () => {
  const html = draw({ empty: true });
  expect(html).toContain('Regent needs a model');
  expect(html).toContain('Add a key');
  expect(html).toContain('Use this computer');
});

test('it says nothing of the kind while it asks, or with a model to pick', () => {
  expect(draw({ loading: true })).not.toContain('Regent needs a model');
  expect(draw({ items: [{ id: 'a/b', label: 'B', current: true }] })).not.toContain('Regent needs a model');
});
