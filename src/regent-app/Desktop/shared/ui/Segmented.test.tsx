import { expect, test } from 'bun:test';
import { renderToStaticMarkup } from 'react-dom/server';
import { Segmented } from './Segmented';

const options = ['OpenRouter', 'TypeSafe', 'This computer'].map((label) => ({ id: label, label }));

test('a row without room goes on in the next line, and never hides a choice', () => {
  for (const look of ['well', 'chips'] as const) {
    const page = renderToStaticMarkup(<Segmented label="Provider" options={options} value="TypeSafe" onChange={() => {}} look={look} />);
    const row = /role="radiogroup"[^>]*class="([^"]*)"/.exec(page)?.[1] ?? '';
    expect(row).toContain('flex-wrap');
    expect(row).not.toContain('overflow');
  }
});
