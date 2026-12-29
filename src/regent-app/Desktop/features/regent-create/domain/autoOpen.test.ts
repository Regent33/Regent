import { expect, test } from 'bun:test';
import { autoOpenTarget } from './autoOpen';

const done = (over: Record<string, unknown> = {}) => ({
  method: 'tool.complete',
  params: {
    session_id: 's1',
    tool: 'create_project',
    is_error: false,
    result_summary: '{"slug":"pitch","dir":"C:\\\\x…',
    ...over,
  },
});

test('a finished create_project in the session on screen opens its project', () => {
  expect(autoOpenTarget(done(), 's1', '/')).toBe('/create/pitch');
  expect(autoOpenTarget(done(), 's1', '/create')).toBe('/create/pitch');
});

test('nothing opens for another session, a failure, another tool or the page already open', () => {
  expect(autoOpenTarget(done(), 's2', '/')).toBeUndefined();
  expect(autoOpenTarget(done(), undefined, '/')).toBeUndefined();
  expect(autoOpenTarget(done({ is_error: true }), 's1', '/')).toBeUndefined();
  expect(autoOpenTarget(done({ tool: 'export_project' }), 's1', '/')).toBeUndefined();
  expect(autoOpenTarget(done({ result_summary: '{"error":"x"}' }), 's1', '/')).toBeUndefined();
  expect(autoOpenTarget(done(), 's1', '/create/pitch')).toBeUndefined();
  expect(autoOpenTarget({ method: 'tool.start', params: done().params }, 's1', '/')).toBeUndefined();
});
