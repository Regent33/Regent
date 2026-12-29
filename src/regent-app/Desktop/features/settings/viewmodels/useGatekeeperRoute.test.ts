// The Test connection line: what answered, or the plain fix for each reason.
import { expect, test } from 'bun:test';
import { describeTest, routeNeeds } from './useGatekeeperRoute';

test('a success names the route, model and latency', () => {
  const line = describeTest({ ok: true, backend: 'typesafe', model_answered: 'jev-1.13.0', latency_ms: 210 });
  expect(line).toBe('TypeSafe answered as jev-1.13.0 in 210 ms');
});

test('a missing key says which keys to add, not "breaker"', () => {
  const line = describeTest({ ok: false, reason: 'no_key' });
  expect(line).toContain('Add the TypeSafe key');
  expect(line).not.toContain('breaker');
});

test('an unknown failure shows the deacon detail', () => {
  expect(describeTest({ ok: false, reason: 'error', detail: 'Auth' })).toBe('Test failed: Auth');
});

test('the route on this computer says what it still needs, in order', () => {
  const route = { kind: 'local', model: '', base_url: '', default_base_url: 'http://localhost:11434/v1', has_key: false, model_options: [], running: false } as const;
  expect(routeNeeds(route)).toContain('http://localhost:11434/v1');
  expect(routeNeeds({ ...route, running: true })).toContain('ollama pull');
  expect(routeNeeds({ ...route, running: true, model_options: ['qwen3:1.7b'] })).toContain('Pick a model');
  expect(routeNeeds({ ...route, running: true, model_options: ['qwen3:1.7b'], model: 'qwen3:1.7b' })).toBeUndefined();
});
