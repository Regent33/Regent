import { expect, test } from 'bun:test';
import { renderToStaticMarkup } from 'react-dom/server';
import { SkillsView } from './SkillsView';

test('skills, tools and connectors are one page with one search', () => {
  const page = renderToStaticMarkup(<SkillsView />);
  for (const tab of ['Skills 0', 'Tools 0', 'Connectors 0']) expect(page).toContain(tab);
  expect(page.match(/type="search"/g)).toHaveLength(1);
  expect(page).toContain('Search skills, tools and connectors');
});
