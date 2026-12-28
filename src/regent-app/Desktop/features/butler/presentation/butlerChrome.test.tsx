import { expect, test } from 'bun:test';
import { renderToStaticMarkup } from 'react-dom/server';
import { CallTop } from './CallTop';
import { Usage } from './InsightsWindow';

test('while your screen is shared the top line says whether he sees it', () => {
  const line = (sharing: boolean, seen: boolean) =>
    renderToStaticMarkup(
      <CallTop windows={[]} titleOf={(id) => id} onToggle={() => {}} status="Listening" busy={false} sharing={sharing} seen={seen} glass={false} />,
    );
  expect(line(false, false)).not.toContain('screen');
  expect(line(true, true)).toContain('can see your screen');
  expect(line(true, false)).toContain('see your screen yet');
});

const usage = { sessions: 1, turns: 2, turnsOk: 2, messages: 4, apiCalls: 126, legacyUsageUnverified: false };

test('a model that never reports tokens shows as not reported, not as zero', () => {
  const html = renderToStaticMarkup(
    <Usage insights={{ ...usage, inputTokens: 0, outputTokens: 0, unreportedUsageCalls: 126 }} />,
  );
  expect(html.match(/Not reported/g)).toHaveLength(2);
  expect(html).not.toContain('amber');
});

test('totals that miss some calls say so', () => {
  const html = renderToStaticMarkup(
    <Usage insights={{ ...usage, inputTokens: 5000, outputTokens: 200, unreportedUsageCalls: 3 }} />,
  );
  expect(html).toContain('5K');
  expect(html).toContain('Calls that reported no tokens, so not counted here: 3');
});
