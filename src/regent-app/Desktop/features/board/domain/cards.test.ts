import { describe, expect, test } from 'bun:test';
import { type Card, inColumn, plainly, readCards, stepsTo } from './cards';

const raw = { id: 'a', title: 'Translate the menu', status: 'todo', description: '', assignee: 'cook', updated_at: 5, started: false, running: false, result: null };
const [card] = readCards([raw]) as [Card];
const as = (more: Partial<Card>): Card => ({ ...card, ...more });

describe('cards', () => {
  test('what cannot be read is left out, and nothing is made up', () => {
    expect(readCards([raw, null, { id: 'b' }, { ...raw, status: 'someday' }])).toEqual([
      { id: 'a', title: 'Translate the menu', status: 'todo', description: '', assignee: 'cook', updatedAt: 5, started: false, running: false, activity: undefined, feedback: undefined, result: undefined, error: undefined },
    ]);
    expect(readCards('nothing')).toEqual([]);
  });

  test('waiting cards stand in their order, the others newest first', () => {
    const cards = [as({ id: '1', updatedAt: 1 }), as({ id: '2', updatedAt: 9 }), as({ id: '3', status: 'done', updatedAt: 1 }), as({ id: '4', status: 'done', updatedAt: 9 })];
    expect(inColumn(cards, 'todo').map((c) => c.id)).toEqual(['1', '2']);
    expect(inColumn(cards, 'done').map((c) => c.id)).toEqual(['4', '3']);
  });

  test('what an agent does is said in words, and the file keeps its name', () => {
    expect(plainly('read_file my_menu.md')).toBe('Read file my_menu.md');
    expect(plainly('remember')).toBe('Remember');
  });

  test('put into a column by hand', () => {
    const steps = (from: Partial<Card>, to: Card['status']) => stepsTo(as(from), to).map(([method, p]) => `${method}${p.status === undefined ? '' : ` ${p.status}`}`);
    expect(steps({}, 'in_progress')).toEqual(['kanban.start']);
    expect(steps({ assignee: undefined }, 'in_progress')).toEqual(['kanban.set_status in_progress']);
    expect(steps({ status: 'done' }, 'in_progress')).toEqual(['kanban.set_status todo', 'kanban.start']);
    expect(steps({ status: 'in_review' }, 'done')).toEqual(['kanban.accept']);
    expect(steps({ status: 'blocked' }, 'done')).toEqual(['kanban.set_status done']);
    expect(steps({ status: 'in_progress', running: true }, 'done')).toEqual([]);
    expect(steps({}, 'todo')).toEqual([]);
  });
});
