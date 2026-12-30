import { expect, test } from 'bun:test';
import { byRecent, clampSize, isEditOf, parseDetail, parseList, slugFromResult } from './project';

test('slug_from_result_reads_a_truncated_summary', () => {
  // The deacon cuts a tool result to a preview, with an ellipsis.
  const cut = '{"slug":"logo-sting","dir":"C:\\\\Users\\\\a\\\\.regent\\\\artifacts\\\\create\\\\logo-sti…';
  expect(slugFromResult(cut)).toBe('logo-sting');
  expect(slugFromResult('  {"slug":"a-2","version":1}')).toBe('a-2');
  // An error, a slug quoted inside text, a bad slug and a non-string all give nothing.
  expect(slugFromResult('{"error":"the page threw: no slug here"}')).toBeUndefined();
  expect(slugFromResult('{"error":"x","slug":"abc"}')).toBeUndefined();
  expect(slugFromResult('{"slug":"Bad_Slug"}')).toBeUndefined();
  expect(slugFromResult('{"slug":"' + 'a'.repeat(49) + '"}')).toBeUndefined();
  expect(slugFromResult(undefined)).toBeUndefined();
});

test('a project row is read once and checked', () => {
  const row = { slug: 'pitch', title: 'Pitch', kind: 'motion', width: 1920, height: 1080, version: 3, fps: 30, duration_s: 8, updated_ms: 5 };
  const detail = parseDetail({ ...row, versions: [1, 2, 'x'], exports: [{ name: 'a.mp4', bytes: 9, modified_ms: 7 }, { bytes: 1 }] });
  expect(detail).toEqual({
    slug: 'pitch', title: 'Pitch', kind: 'motion', width: 1920, height: 1080, version: 3, fps: 30, durationS: 8, updatedMs: 5,
    versions: [1, 2], exports: [{ name: 'a.mp4', bytes: 9, modifiedMs: 7 }],
  });
  // A screen has no timing; an unknown kind, a bad slug and a missing size drop the row.
  expect(parseDetail({ ...row, kind: 'mockup', fps: undefined, duration_s: undefined })?.durationS).toBeUndefined();
  const bad = [{ ...row, kind: 'poster' }, { ...row, slug: '../x' }, { ...row, width: undefined }, null, 'x'];
  expect(parseList([row, ...bad]).map((p) => p.slug)).toEqual(['pitch']);
  expect(parseList({ not: 'a list' })).toEqual([]);
});

test('a version the timeline check warned about is marked, and junk is no warning', () => {
  const row = { slug: 'pitch', title: 'Pitch', kind: 'motion', width: 1920, height: 1080, version: 3, versions: [1, 2], exports: [] };
  expect(parseDetail({ ...row, warnings: ['nothing changes after 12.6 s of duration_s=180'] })?.offTimeline).toBe(true);
  for (const warnings of [[], undefined, 'nothing', [7, null]]) {
    expect(parseDetail({ ...row, warnings })?.offTimeline).toBeUndefined();
  }
});

test('a custom size is even and inside what a render accepts', () => {
  expect(clampSize(1921, 1079)).toEqual({ width: 1922, height: 1080 });
  expect(clampSize(4000, 2)).toEqual({ width: 3840, height: 16 });
});

const done = (over: Record<string, unknown> = {}) => ({
  method: 'tool.complete',
  params: { tool: 'create_project', is_error: false, result_summary: '{"slug":"pitch","dir":"C:\\\\x…', session_id: 'other', ...over },
});

test('an edit of the open project from any session asks the page to refresh', () => {
  // From another session or window too: the open slug is what matters, not who made it.
  expect(isEditOf(done(), 'pitch')).toBe(true);
  expect(isEditOf(done({ session_id: 'mine' }), 'pitch')).toBe(true);
  // Another project, a failed call, another tool, another event, nothing open: no refresh.
  expect(isEditOf(done(), 'other-one')).toBe(false);
  expect(isEditOf(done({ is_error: true }), 'pitch')).toBe(false);
  expect(isEditOf(done({ tool: 'export_project' }), 'pitch')).toBe(false);
  expect(isEditOf({ ...done(), method: 'tool.start' }, 'pitch')).toBe(false);
  expect(isEditOf(done(), undefined)).toBe(false);
  expect(isEditOf(done({ result_summary: '{"error":"x","slug":"pitch"}' }), 'pitch')).toBe(false);
});

test('recent creations come newest first, and the list given is not changed', () => {
  const row = (slug: string, updatedMs: number) => ({ slug, title: slug, kind: 'motion' as const, width: 1, height: 1, version: 1, updatedMs });
  const rows = [row('a', 1), row('c', 3), row('b', 2)];
  expect(byRecent(rows).map((r) => r.slug)).toEqual(['c', 'b', 'a']);
  expect(rows.map((r) => r.slug)).toEqual(['a', 'c', 'b']);
});
