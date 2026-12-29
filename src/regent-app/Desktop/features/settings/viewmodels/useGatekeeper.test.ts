// What the Gatekeeper panel says about today and each recent decision.
import { expect, test } from 'bun:test';
import { type GatekeeperStatus, decisionLine, staysHere, todayLine } from './useGatekeeper';

test('today reads as decisions, fallbacks, speed and spend', () => {
  const s = {
    spent_today_usd: 0.000118,
    daily_budget_usd: 0.5,
    today: { decisions: 10, fallbacks: 1, p50_ms: 820, p95_ms: 1400 },
  } as unknown as GatekeeperStatus;
  expect(todayLine(s)).toBe('10 decisions, 1 fell back. Typically 820 ms. $0.0001 of $0.50 spent.');
  const quiet = { ...s, today: { decisions: 0, fallbacks: 0, p50_ms: null } } as GatekeeperStatus;
  expect(todayLine(quiet)).toBe('0 decisions, 0 fell back. $0.0001 of $0.50 spent.');
});

test('a decision says what Jev answered, or why it fell back', () => {
  const answered = decisionLine({ id: 1, ts: 0, kind: 'turn_setup', action: 'none', latency_ms: 610 });
  expect(answered).toContain('turn setup → none · 610 ms');
  const fell = decisionLine({ id: 2, ts: 0, kind: 'turn_setup', fallback: 'timeout' });
  expect(fell).toContain('turn setup → fell back (timeout)');
  const late = decisionLine({ id: 3, ts: 0, kind: 'turn_setup', fallback: 'late', latency_ms: 910 });
  expect(late).toContain('turn setup → answered, too late to use · 910 ms');
});

test('nothing to agree to only while every route is on this computer', () => {
  const routes = (...kinds: string[]) => ({ backends: kinds.map((kind) => ({ kind })) }) as unknown as GatekeeperStatus;
  expect(staysHere(routes('local'))).toBe(true);
  expect(staysHere(routes('local', 'openrouter'))).toBe(false);
  expect(staysHere(routes())).toBe(false);
  expect(staysHere(undefined)).toBe(false);
});
