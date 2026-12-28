import { expect, test } from 'bun:test';
import { GATEWAY_PLATFORMS, gatewayFields } from './platforms';

test('every inbound platform exposes its required fields and excludes unrelated keys', () => {
  expect(new Set(GATEWAY_PLATFORMS.map((p) => p.id)).size).toBe(18);
  for (const p of GATEWAY_PLATFORMS) {
    const fields = p.required.map((name) => ({ name, group: 'messaging', set: true }));
    expect(gatewayFields(p, []).missing).toEqual(p.required);
    expect(gatewayFields(p, [...fields, { name: 'LLM_API_KEY', group: 'llm', set: true }])).toEqual({
      fields, missing: [],
    });
    fields[0].set = false;
    expect(gatewayFields(p, fields).missing).toEqual([p.required[0]]);
  }
});
