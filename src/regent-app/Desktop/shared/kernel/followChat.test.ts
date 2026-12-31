import { expect, test } from 'bun:test';
import { type FollowedRow, followChat } from '../../../../shared/contracts/followChat';

/** The stored chat, as the engine answers for it. */
function rig() {
  const stored: (FollowedRow & { id: number })[] = [{ id: 1, role: 'user' }, { id: 2, role: 'assistant' }];
  const shown: number[] = [];
  const at = { busy: false, tip: 2 };
  const chat = followChat<FollowedRow>({
    busy: () => at.busy,
    show: (rows) => shown.push(...rows.map((r) => r.id ?? 0)),
    read: async (after, seen) => ({ tip: at.tip, rows: at.tip <= after || at.tip === seen ? null : stored.filter((r) => r.id > after) }),
  });
  const add = (row: FollowedRow & { id: number }) => { stored.push(row); at.tip = row.id; };
  return { chat, shown, at, add, stored };
}
const step = (id: number, result: string | null) => ({ id, role: 'assistant', tool_calls: ['terminal'], tool_call_details: [{ result_summary: result }] });

test('what another engine adds to an open chat comes in, once', async () => {
  const { chat, shown, add } = rig();
  await chat.look();
  expect(shown).toEqual([]); // it stands there already
  add({ id: 3, role: 'user' });
  await chat.look();
  await chat.look();
  add({ id: 4, role: 'assistant' });
  await chat.look();
  expect(shown).toEqual([3, 4]);
});

test('a step is told when its answer is there', async () => {
  const { chat, shown, at, add, stored } = rig();
  await chat.look();
  add({ id: 3, role: 'user' });
  add(step(4, null));
  await chat.look();
  expect(shown).toEqual([3]);
  stored[3] = step(4, 'ok');
  at.tip = 5; // the answer's own row
  await chat.look();
  expect(shown).toEqual([3, 4]);
});

test('a turn of this window is not told twice', async () => {
  const { chat, shown, at, add } = rig();
  await chat.look();
  at.busy = true;
  chat.own();
  add({ id: 3, role: 'user' });
  await chat.look();
  at.busy = false;
  await chat.look();
  add({ id: 4, role: 'user' });
  await chat.look();
  expect(shown).toEqual([4]);
});

test('an engine from before says nothing, and nothing breaks', async () => {
  const chat = followChat<FollowedRow>({ busy: () => false, show: () => { throw new Error('shown'); }, read: async () => [] as never });
  await chat.look();
  await chat.look();
});
