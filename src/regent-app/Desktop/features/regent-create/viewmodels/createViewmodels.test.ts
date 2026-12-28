// The viewmodels' wiring for the Part D critic's M3, M6 and M7: what each hook
// hands to its listener, driven here with fakes in place of the window, the
// deacon client and the deacon bus.
import { expect, test } from 'bun:test';
import { type ExportEvent, noExports, reduceExports } from '@/features/regent-create/domain/exports';
import { createSeeker } from '@/features/regent-create/domain/previewClock';
import type { DeaconEvent, DeaconFilter } from '@/shared/state/deaconBus';
import { forwardExports } from './useExports';
import { frameListener } from './usePreview';
import { watchEdits } from './useProject';

test('M3: a seek error from the frame frees the scrub bar and is shown', () => {
  const own = {};
  const sent: unknown[] = [];
  const seeker = createSeeker((m) => sent.push(m), () => {});
  const shown: unknown[] = [];
  const hear = frameListener(() => own, seeker, () => 0, (effect) => shown.push(effect));
  seeker.seek(100);
  seeker.seek(900); // held: the first seek has not painted
  // Another window saying the same thing is not heard.
  hear({ source: {}, data: { regent: 'error', message: 'not me' } });
  expect(shown).toEqual([]);
  // The frame threw while painting: the held seek goes out and the error shows.
  hear({ source: own, data: { regent: 'error', message: 'boom' } });
  expect(shown).toEqual([{ problem: 'boom' }]);
  expect(sent.at(-1)).toEqual({ regent: 'seek', ms: 900 });
  hear({ source: own, data: { regent: 'seeked' } });
  seeker.seek(1500);
  expect(sent.at(-1)).toEqual({ regent: 'seek', ms: 1500 });
});

test('a backward scrub replays on a fresh frame, and the frame going away is not heard', () => {
  // A reload remounts the iframe, so the frame's window is a new one.
  let frame = {};
  let ms = 0;
  const log = { sent: [] as unknown[], reloads: 0 };
  const seeker = createSeeker(
    (m) => log.sent.push(m),
    () => {
      log.reloads++;
      frame = {};
    },
  );
  const hear = frameListener(() => frame, seeker, () => ms, () => {});
  const first = frame;
  hear({ source: first, data: { regent: 'ready', screens: [] } });
  hear({ source: first, data: { regent: 'seeked' } });
  ms = 8000;
  seeker.seek(ms);
  hear({ source: first, data: { regent: 'seeked' } });
  ms = 2000;
  seeker.seek(ms);
  expect(log.reloads).toBe(1);
  // The old frame's late answer is not the new frame's.
  hear({ source: first, data: { regent: 'ready', screens: [] } });
  expect(log.sent).toEqual([{ regent: 'seek', ms: 0 }, { regent: 'seek', ms: 8000 }]);
  hear({ source: frame, data: { regent: 'ready', screens: [] } });
  expect(log.sent.at(-1)).toEqual({ regent: 'seek', ms: 2000 });
  expect(log.reloads).toBe(1);
});

test('M6: an export that ends before its reply arrives still ends, and only the open project refreshes', () => {
  let push: (event: ExportEvent) => void = () => {};
  let state = noExports;
  let refreshed = 0;
  let open: string | undefined = 'pitch';
  const stop = forwardExports(
    { onExport: (handler) => ((push = handler), () => {}) },
    (event) => (state = reduceExports(state, event)),
    () => open,
    () => refreshed++,
  );
  // The deacon's done line for j1 is heard before create.export's reply names j1.
  push({ type: 'done', job: 'j1', slug: 'pitch', error: 'no chrome' });
  expect(state.jobs).toEqual([
    { job: 'j1', slug: 'pitch', format: undefined, state: 'failed', fraction: 0, paths: [], error: 'no chrome' },
  ]);
  expect(refreshed).toBe(1);
  // Then the reply: it names the format and never brings the job back to life.
  state = reduceExports(state, { type: 'started', job: 'j1', slug: 'pitch', format: 'pdf' });
  expect(state.jobs[0]).toMatchObject({ format: 'pdf', state: 'failed' });
  // Another project's end goes to the reducer but does not refresh this page.
  push({ type: 'done', job: 'j2', slug: 'other', paths: ['x.pdf'] });
  open = undefined;
  push({ type: 'done', job: 'j3', slug: 'pitch', paths: ['y.pdf'] });
  expect(refreshed).toBe(1);
  expect(state.jobs.map((j) => j.job)).toEqual(['j3', 'j2', 'j1']);
  expect(typeof stop).toBe('function');
});

test('M7: an edit of the open project from any session refreshes it', () => {
  let filter: DeaconFilter | undefined;
  let hear: (event: DeaconEvent) => void = () => {};
  let refreshed = 0;
  let open: string | undefined = 'pitch';
  watchEdits(
    (f, handler) => {
      filter = f;
      hear = handler;
      return () => {};
    },
    () => open,
    () => refreshed++,
  );
  // Every session's tool.complete is heard, not only this page's own.
  expect(filter).toEqual({ method: 'tool.complete' });
  const edit = (slug: string, session: string) => ({
    method: 'tool.complete',
    params: { tool: 'create_project', is_error: false, session_id: session, result_summary: `{"slug":"${slug}","dir":"C:\\\\x…` },
  });
  hear(edit('pitch', 'main-chat'));
  hear(edit('pitch', 'second-window'));
  hear(edit('other', 'main-chat'));
  expect(refreshed).toBe(2);
  open = undefined;
  hear(edit('pitch', 'main-chat'));
  expect(refreshed).toBe(2);
});
