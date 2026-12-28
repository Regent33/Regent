import { expect, test } from 'bun:test';
import { renderToStaticMarkup } from 'react-dom/server';
import { t } from '@/shared/i18n/t';
import { Guard } from './Guard';

test('a page that works is left alone, one that failed says so and can be loaded again', () => {
  expect(renderToStaticMarkup(<Guard><p>Hello</p></Guard>)).toBe('<p>Hello</p>');
  const guard = new Guard({ children: 'Hello' });
  guard.state = Guard.getDerivedStateFromError();
  const page = renderToStaticMarkup(<>{guard.render()}</>);
  expect(page).not.toContain('Hello');
  expect(page).toContain(t().ui.stopped);
  expect(page).toContain(t().ui.loadAgain);
});
