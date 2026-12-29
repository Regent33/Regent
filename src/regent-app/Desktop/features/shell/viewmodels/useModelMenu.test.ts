// The status-bar model menu: the id stays whole (model.set takes it), the row
// shows the provider once.
import { expect, test } from 'bun:test';
import { toOption } from './useModelMenu';

test('a row keeps its canonical id and shows the provider once', () => {
  const row = toOption({
    id: 'nvidia/nvidia/nemotron-3-ultra-550b-a55b',
    display_name: 'nvidia/nvidia/nemotron-3-ultra-550b-a55b',
    current: true,
  });
  expect(row).toEqual({
    id: 'nvidia/nvidia/nemotron-3-ultra-550b-a55b',
    label: 'Nemotron 3 Ultra 550B A55B',
    from: 'nvidia',
    current: true,
  });
  expect(toOption({ id: 'claude-sonnet-4-6', display_name: 'Claude Sonnet 4.6' })?.label).toBe('Claude Sonnet 4.6');
  expect(toOption({ display_name: 'no id' })).toBeUndefined();
});
