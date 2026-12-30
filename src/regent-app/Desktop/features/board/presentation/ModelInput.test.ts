import { expect, test } from 'bun:test';
import { modelOptions } from './ModelInput';

test('the chat\'s model comes first, and an unknown one stays while it is picked', () => {
  const rows = [{ id: 'mine/m1', display_name: 'm1' }, { id: 7 }];
  expect(modelOptions(rows, 'mine/m1', 'Same').map((o) => o.value)).toEqual(['', 'mine/m1']);
  expect(modelOptions(rows, 'gpt five', 'Same').map((o) => o.value)).toEqual(['', 'gpt five', 'mine/m1']);
  expect(modelOptions([], '', 'Same')).toEqual([{ value: '', label: 'Same' }]);
});
