import { expect, test } from 'bun:test';
import { renderToStaticMarkup } from 'react-dom/server';
import type { Step } from '@/features/shell/viewmodels/useAppUpdate';
import { t } from '@/shared/i18n/t';
import { UpdateCard } from './UpdateCard';

const nothing = () => {};
const card = (step: Step, jobs?: string) =>
  renderToStaticMarkup(
    <UpdateCard
      step={step}
      have="0.2.0"
      latest="0.3.0"
      jobs={jobs}
      onDownload={nothing}
      onCancel={nothing}
      onOpen={nothing}
      onNotes={nothing}
      onLater={nothing}
    />,
  );
const buttons = (html: string) => [...html.matchAll(/<button[^>]*>([^<]*)<\/button>/g)].map((m) => m[1]);

test('the offer names both versions and opens nothing by itself', () => {
  const html = card({ at: 'offer' });
  expect(html).toContain('0.2.0');
  expect(html).toContain('0.3.0');
  expect(buttons(html)).toEqual(['What&#x27;s new', 'Download and install']);
});

test('a download shows how far it is and can be cancelled', () => {
  const html = card({ at: 'downloading', percent: 42 });
  expect(html).toContain('role="progressbar"');
  expect(html).toContain('aria-valuenow="42"');
  expect(html).toContain('42%');
  expect(buttons(html)).toEqual(['Cancel']);
  // Before the first number there is no "0%" to read out.
  expect(card({ at: 'downloading', percent: 0 })).not.toContain('aria-valuenow');
});

test('before Setup opens, the card says what will happen and what stays', () => {
  const html = card({ at: 'ready', version: '0.3.0' });
  expect(html).toContain('Regent closes and Setup opens');
  expect(html).toContain('chats, keys and settings stay');
  expect(buttons(html)).toEqual(['Not now', 'Close Regent and open Setup']);
  expect(card({ at: 'ready', version: '0.3.0' }, '1 job is running.')).toContain('1 job is running.');
});

test('it names the version that was downloaded, if a newer one came out since', () => {
  expect(card({ at: 'ready', version: '0.3.1' })).toContain('Regent 0.3.1');
});

test('while Setup opens, nothing can be clicked twice', () => {
  expect(card({ at: 'opening' })).toMatch(/<button[^>]*disabled=""/);
});

test('every problem has its own words, and the release page is one click away', () => {
  const seen = new Set<string>();
  for (const problem of Object.keys(t().appUpdate.problems) as (keyof ReturnType<typeof t>['appUpdate']['problems'])[]) {
    const html = card({ at: 'failed', problem });
    expect(html).toContain('role="alert"');
    expect(buttons(html)).toEqual(['Open the release page', 'Try again']);
    seen.add(html);
  }
  expect(seen.size).toBe(Object.keys(t().appUpdate.problems).length);
});
