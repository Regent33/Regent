import { expect, test } from 'bun:test';
import { renderToStaticMarkup } from 'react-dom/server';
import { MemoryRouter } from 'react-router-dom';
import type { ExportJob } from '@/features/regent-create/domain/exports';
import type { ProjectDetail, ProjectSummary } from '@/features/regent-create/domain/project';
import type { CreateChat } from '@/features/regent-create/viewmodels/useCreateChat';
import type { Preview } from '@/features/regent-create/viewmodels/usePreview';
import { CreatePage, type CreatePageProps } from './CreatePage';
import { ExportMenu } from './ExportMenu';
import { Transport } from './Transport';

const noop = () => {};
const motion: ProjectDetail = {
  slug: 'pitch', title: 'Pitch', kind: 'motion', width: 1920, height: 1080, version: 2, fps: 30, durationS: 8,
  updatedMs: 1, versions: [1], exports: [{ name: 'pitch.mp4', bytes: 2048, modifiedMs: 5 }],
};
const mockup: ProjectDetail = { ...motion, slug: 'shop', title: 'Shop', kind: 'mockup', fps: undefined, durationS: undefined };
const card: ProjectSummary = { slug: 'old', title: 'Old one', kind: 'mockup', width: 10, height: 10, version: 1, updatedMs: 0 };
const chat: CreateChat = {
  state: { items: [], busy: false }, submit: noop, reset: noop, takeUp: noop, dismiss: noop, send: noop, stop: noop, respondApproval: noop, respondQuestion: noop,
};
const exportsOf = (jobs: readonly ExportJob[] = []) => ({
  jobs, start: noop, startError: undefined, busy: (f: string) => jobs.some((j) => j.format === f && j.state === 'working'),
});

const page = (over: Partial<CreatePageProps> = {}) =>
  renderToStaticMarkup(
    <MemoryRouter>
      <CreatePage
        slug={undefined} detail={undefined} problem={undefined} recent={{ rows: [card], problem: undefined }}
        chat={chat} exports={exportsOf()} now={1} windows={false}
        onBack={noop} onOpen={noop} onRestore={noop} onSize={noop} onReveal={noop}
        {...over}
      />
    </MemoryRouter>,
  );

const ENGINE_OLD = 'This Regent engine is too old for Create. Update Regent and restart it.';

test('the start page has no side column and offers the kind, Auto first', () => {
  const html = page();
  expect(html).not.toContain('aria-label="Conversation"');
  expect(html).not.toContain('aria-label="Preview"');
  expect(html).toContain('role="radiogroup" aria-label="Kind"');
  const labels = [...html.matchAll(/<input type="radio"[^>]*>.*?<span>([^<]+)<\/span>/g)].map((m) => m[1]);
  expect(labels).toEqual(['Auto', 'Motion', 'Mockup', 'Prototype']);
  expect(html.match(/checked=""/g)).toHaveLength(1);
  expect(html).toContain('Old one');
  expect(html).toContain('Made lately');
  // No creations yet: no empty heading either.
  expect(page({ recent: { rows: [], problem: undefined } })).not.toContain('Made lately');
});

test('an engine without create.* says so and turns the prompt box off with the reason', () => {
  for (const html of [
    page({ recent: { rows: [], problem: { kind: 'outdated' } } }),
    // create.get on an old engine, with a project in the address.
    page({ slug: 'pitch', problem: { kind: 'outdated' } }),
  ]) {
    expect(html.replaceAll('&#x27;', "'")).toContain(ENGINE_OLD);
    const box = /<textarea[^>]*>/.exec(html)?.[0] ?? '';
    expect(box).toContain('disabled=""');
    expect(box).toContain('title="Update Regent to use Create"');
    const banner = /id="([^"]+)" role="alert"/.exec(html)?.[1];
    expect(banner).not.toBeUndefined();
    expect(box).toContain(`aria-describedby="${banner}"`);
    // The kind goes off with the box.
    expect(html).toContain('<fieldset disabled=""');
  }
  // A working engine leaves the box on.
  expect(/<textarea[^>]*>/.exec(page())?.[0]).not.toContain('disabled=""');
  expect(page()).not.toContain('<fieldset disabled=""');
});

test('a project shows the header, two panes and the export button', () => {
  const html = page({ slug: 'pitch', detail: motion });
  expect(html).toContain('<h1');
  expect(html).toContain('Pitch');
  expect(html).toContain('aria-label="All creations"');
  expect(html).toContain('1920×1080, 30 fps, 8 s');
  for (const pane of ['Conversation', 'Preview']) expect(html).toContain(`aria-label="${pane}"`);
  expect(html).toMatch(/aria-haspopup="dialog"[^>]*>.*?History/);
  expect(html).toMatch(/aria-haspopup="dialog"[^>]*>.*?Export/);
  // The frame is sandboxed to scripts only, on the project's own address.
  const frame = /<iframe[^>]*>/.exec(html)?.[0] ?? '';
  expect(frame).toContain('sandbox="allow-scripts"');
  expect(frame).toContain('src="regent-create://localhost/pitch/index.html?clock=1"');
});

test('a project still opening keeps the layout and draws a skeleton, not a spinner', () => {
  const html = page({ slug: 'pitch' });
  for (const pane of ['Conversation', 'Preview']) expect(html).toContain(`aria-label="${pane}"`);
  expect(html).toContain('role="status"');
  expect(html).not.toContain('<iframe');
});

// It said "Making your creation" for ever, next to the error that ended it.
test('the stage says when nothing was made, and stops waiting', () => {
  const asked = (busy: boolean) =>
    page({ chat: { ...chat, state: { items: [{ kind: 'user', id: 1, text: 'A title card' }] as never, busy } } });
  expect(asked(true)).toContain('Making your creation');
  const html = asked(false);
  expect(html).not.toContain('Making your creation');
  expect(html).toContain('Nothing to show yet');
  expect(html).not.toContain('motion-safe:animate-pulse');
});

const exportMenu = (detail: ProjectDetail, jobs: readonly ExportJob[] = []) =>
  renderToStaticMarkup(<ExportMenu detail={detail} exports={exportsOf(jobs)} onReveal={noop} defaultOpen />);
const rowOf = (html: string, label: string) => html.split('<button').find((b) => b.includes(`>${label}</span>`)) ?? '';

test('the export popover lists only what the kind exports, and holds a running format', () => {
  const still = exportMenu(mockup);
  for (const shown of ['PNG per screen', 'PDF', 'HTML']) expect(still).toContain(`>${shown}</span>`);
  for (const hidden of ['MP4', 'MOV (transparent)', 'WebM', 'GIF', 'Poster']) expect(still).not.toContain(`>${hidden}</span>`);
  const html = exportMenu(motion, [{ job: 'j', slug: 'pitch', format: 'webm', state: 'working', fraction: 0.42, paths: [] }]);
  expect(rowOf(html, 'WebM')).toMatch(/^[^>]*disabled=""/);
  expect(rowOf(html, 'MP4')).not.toMatch(/^[^>]*disabled=""/);
  expect(html).toContain('aria-valuenow="42"');
  expect(html).toContain('pitch.mp4');
});

const preview = (over: Partial<Preview>): Preview => ({
  frame: { current: null }, frameKey: 'pitch@2#0', box: { current: null }, size: { width: 1920, height: 1080 }, scale: 0.5, ms: 0,
  durationMs: 0, playing: false, loop: true, preset: 'own', custom: { width: 1280, height: 720 }, screens: [],
  screen: undefined, problem: undefined, toggle: noop, scrub: noop, setLoop: noop, setPreset: noop, setCustom: noop,
  showScreen: noop, ...over,
});

test('the transport shows screen tabs for a mockup and a scrub for a motion', () => {
  const screens = renderToStaticMarkup(
    <Transport detail={mockup} preview={preview({ screens: ['Pricing', 'Checkout'], screen: 'Pricing' })} onSize={noop} />,
  );
  expect(screens).toContain('aria-label="Screens"');
  expect(screens).toContain('Checkout');
  expect(screens).not.toContain('Position in the animation');
  const timed = renderToStaticMarkup(<Transport detail={motion} preview={preview({ durationMs: 8000 })} onSize={noop} />);
  expect(timed).toMatch(/<input type="range" aria-label="Position in the animation"/);
  expect(timed).toContain('aria-label="Play"');
  expect(timed).toContain('aria-pressed="true"');
  expect(timed).not.toContain('aria-label="Screens"');
});

test('a motion whose latest write was warned about gets one quiet line under the stage', () => {
  const note = 'fully follow the timeline, so the preview may differ from the export';
  const bar = (detail: ProjectDetail) =>
    renderToStaticMarkup(<Transport detail={detail} preview={preview({ durationMs: 8000 })} onSize={noop} />);
  expect(bar({ ...motion, offTimeline: true })).toContain(note);
  expect(bar(motion)).not.toContain(note);
});

test('project controls offer archive and guarded delete on recent projects', () => {
  const html = page({ recent: { rows: [card], problem: undefined, manage: async () => undefined } });
  expect(html).toContain('aria-label="Archive Old one"');
  expect(html).toContain('aria-label="Delete Old one"');
  expect(html).not.toContain('Delete it');
  expect(html).toContain('Add pictures or clips to go by');
  expect(html).toContain('video/mp4');
});

test('archived projects are hidden from the default list and remain discoverable', () => {
  const html = page({ recent: { rows: [{ ...card, title: 'Test archive only', archived: true }], problem: undefined, manage: async () => undefined } });
  expect(html).toContain('>Archived</button>');
  expect(html.includes('Test archive only')).toBe(false);
});
