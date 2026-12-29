import { expect, test } from 'bun:test';
import {
  type ExportEvent,
  type ExportJob,
  FORMATS,
  fileName,
  fileNameParts,
  formatsFor,
  groupedFormats,
  isRunning,
  jobsFor,
  noExports,
  reduceExports,
  wireOf,
  toExportEvent,
} from './exports';

const run = (events: ExportEvent[]) => events.reduce(reduceExports, noExports);

test('export_progress_updates_only_its_project', () => {
  const state = run([
    { type: 'started', job: 'job-1', slug: 'alpha', format: 'mp4' },
    { type: 'started', job: 'job-2', slug: 'beta', format: 'pdf' },
    { type: 'progress', job: 'job-1', slug: 'alpha', fraction: 0.4 },
    // Wrong project for that job id: it is another job of that project, not job-2.
    { type: 'progress', job: 'job-2', slug: 'alpha', fraction: 0.9 },
  ]);
  expect(jobsFor(state, 'alpha').map((j) => [j.job, j.fraction])).toEqual([['job-2', 0.9], ['job-1', 0.4]]);
  expect(jobsFor(state, 'beta').map((j) => [j.job, j.fraction])).toEqual([['job-2', 0]]);
});

test('a job finishes once, never goes backwards, and keeps its files or its error', () => {
  const state = run([
    { type: 'started', job: 'j1', slug: 'a', format: 'html' },
    { type: 'progress', job: 'j1', slug: 'a', fraction: 0.6 },
    { type: 'progress', job: 'j1', slug: 'a', fraction: 0.2 },
    { type: 'done', job: 'j1', slug: 'a', paths: ['C:\\x\\a.html'] },
    { type: 'progress', job: 'j1', slug: 'a', fraction: 0.1 },
    { type: 'started', job: 'j2', slug: 'a', format: 'mp4' },
    { type: 'done', job: 'j2', slug: 'a', error: 'a mockup has no video' },
  ]);
  const [j2, j1] = state.jobs;
  expect(j1).toMatchObject({ state: 'done', fraction: 1, paths: ['C:\\x\\a.html'] });
  expect(j2).toMatchObject({ state: 'failed', error: 'a mockup has no video' });
});

test('a done line that beats its own started line still ends the job, and started keeps it', () => {
  // A fast failure: the deacon's done line is handled in the same task as the
  // reply that names the job, so it arrives first. The job must not spin forever.
  const early = run([{ type: 'done', job: 'j1', slug: 'a', error: 'no chrome' }]);
  expect(early.jobs).toHaveLength(1);
  expect(early.jobs[0]).toMatchObject({ job: 'j1', slug: 'a', state: 'failed', error: 'no chrome' });
  // The started line that follows names the format; it never un-ends the job.
  const after = [{ type: 'started', job: 'j1', slug: 'a', format: 'pdf' } as const].reduce(reduceExports, early);
  expect(after.jobs).toHaveLength(1);
  expect(after.jobs[0]).toMatchObject({ format: 'pdf', state: 'failed', error: 'no chrome' });
});

test('a progress line for a job the page has not met yet creates it, working', () => {
  const state = run([{ type: 'progress', job: 'j9', slug: 'a', fraction: 0.5 }]);
  expect(state.jobs[0]).toMatchObject({ job: 'j9', slug: 'a', state: 'working', fraction: 0.5 });
  const done = run([{ type: 'done', job: 'j9', slug: 'a', paths: ['p.png'] }]);
  expect(done.jobs[0]).toMatchObject({ state: 'done', fraction: 1, paths: ['p.png'] });
});

test('the deacon notifications become events, and junk does not', () => {
  expect(toExportEvent('create.export.progress', { job: 'j', slug: 's', fraction: 0.5 })).toEqual({
    type: 'progress', job: 'j', slug: 's', fraction: 0.5,
  });
  expect(toExportEvent('create.export.done', { job: 'j', slug: 's', paths: ['p', 3] })).toEqual({
    type: 'done', job: 'j', slug: 's', paths: ['p'],
  });
  expect(toExportEvent('create.export.done', { job: 'j', slug: 's', error: 'no' })).toEqual({
    type: 'done', job: 'j', slug: 's', error: 'no',
  });
  expect(toExportEvent('create.export.progress', { job: 'j', fraction: 1 })).toBeUndefined();
  expect(toExportEvent('message.delta', { job: 'j', slug: 's' })).toBeUndefined();
});

test('each kind is offered what it can export', () => {
  const ids = (k: 'motion' | 'mockup' | 'prototype') => formatsFor(k).map((f) => f.id);
  expect(ids('motion')).toEqual(['mp4', 'hevc', 'mov', 'webm', 'gif', 'html', 'pdf', 'poster']);
  expect(ids('mockup')).toEqual(['html', 'pdf', 'png']);
  expect(ids('prototype')).toEqual(['mp4', 'html', 'pdf', 'png']);
});

test('exports are grouped as video, images and documents, only with formats the kind has', () => {
  const grouped = (k: 'motion' | 'mockup' | 'prototype') =>
    groupedFormats(k).map((g) => [g.id, g.formats.map((f) => f.id)]);
  expect(grouped('motion')).toEqual([
    ['video', ['mp4', 'hevc', 'mov', 'webm', 'gif']],
    ['images', ['poster']],
    ['documents', ['pdf', 'html']],
  ]);
  expect(grouped('mockup')).toEqual([['images', ['png']], ['documents', ['pdf', 'html']]]);
  expect(grouped('prototype')).toEqual([
    ['video', ['mp4']],
    ['images', ['png']],
    ['documents', ['pdf', 'html']],
  ]);
  // Every offered format is in exactly one group.
  for (const k of ['motion', 'mockup', 'prototype'] as const) {
    expect(groupedFormats(k).flatMap((g) => g.formats.map((f) => f.id)).sort()).toEqual(
      formatsFor(k).map((f) => f.id).sort(),
    );
  }
});

test('a format is running only while its own job works', () => {
  const job = (format: ExportJob['format'], state: ExportJob['state']): ExportJob => ({
    job: `${format}-${state}`, slug: 'a', format, state, fraction: 0, paths: [],
  });
  const jobs = [job('mp4', 'working'), job('pdf', 'done'), job('gif', 'failed')];
  expect(isRunning(jobs, 'mp4')).toBe(true);
  expect(isRunning(jobs, 'pdf')).toBe(false);
  expect(isRunning(jobs, 'gif')).toBe(false);
  expect(isRunning(jobs, 'html')).toBe(false);
});

test('a file name is the last part of a path of either kind', () => {
  expect(fileName('C:\\Users\\a\\exports\\pitch-1.mp4')).toBe('pitch-1.mp4');
  expect(fileName('/home/a/exports/pitch-1.mp4')).toBe('pitch-1.mp4');
  expect(fileName('pitch.mp4')).toBe('pitch.mp4');
});

test('a long file name gives up its middle: the stamp and the format stay', () => {
  expect(fileNameParts('launch-sting-20261120-101500.mp4')).toEqual(['launch-sting-', '20261120-101500.mp4']);
  expect(fileNameParts('launch-sting-20261119-180210.gif')).toEqual(['launch-sting-', '20261119-180210.gif']);
  // No stamp: only the format is kept whole.
  expect(fileNameParts('launch-sting.mov')).toEqual(['launch-sting', '.mov']);
  expect(fileNameParts('README')).toEqual(['README', '']);
});

test('the H.265 row asks the deacon for an mp4 with the h265 codec', () => {
  const of = (id: string) => FORMATS.find((f) => f.id === id)!;
  expect(wireOf(of('hevc'))).toEqual({ format: 'mp4', codec: 'h265' });
  expect(wireOf(of('mp4'))).toEqual({ format: 'mp4' });
  expect(wireOf(of('pdf'))).toEqual({ format: 'pdf' });
});
