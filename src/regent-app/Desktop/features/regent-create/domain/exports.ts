// Exports from the page: which formats a kind offers, how they are grouped,
// and the state of each running export. Every event from the deacon carries
// the project and the job it belongs to, and the reducer touches only the job
// whose id AND project both match, so two exports (or two projects) never
// share a progress bar.
import type { Kind } from './project';

export type FormatId = 'html' | 'pdf' | 'png' | 'poster' | 'mp4' | 'hevc' | 'mov' | 'webm' | 'gif';

export interface FormatDef {
  readonly id: FormatId;
  readonly kinds: readonly Kind[];
  /** Names the label and the one-line help in the i18n file. */
  readonly key: FormatId;
  /** What the deacon is asked for, when it differs from `id` (H.265 is an mp4). */
  readonly format?: string;
  readonly codec?: 'h265';
}

/** In the order the deacon's formats are listed. */
export const FORMATS: readonly FormatDef[] = [
  { id: 'mp4', kinds: ['motion', 'prototype'], key: 'mp4' },
  { id: 'hevc', kinds: ['motion'], key: 'hevc', format: 'mp4', codec: 'h265' },
  { id: 'mov', kinds: ['motion'], key: 'mov' },
  { id: 'webm', kinds: ['motion'], key: 'webm' },
  { id: 'gif', kinds: ['motion'], key: 'gif' },
  { id: 'html', kinds: ['motion', 'mockup', 'prototype'], key: 'html' },
  { id: 'pdf', kinds: ['motion', 'mockup', 'prototype'], key: 'pdf' },
  { id: 'png', kinds: ['mockup', 'prototype'], key: 'png' },
  { id: 'poster', kinds: ['motion'], key: 'poster' },
];

/** The `create.export` arguments for a format. */
export const wireOf = (f: FormatDef): { format: string; codec?: 'h265' } =>
  f.codec === undefined ? { format: f.format ?? f.id } : { format: f.format ?? f.id, codec: f.codec };

export const formatsFor = (kind: Kind): readonly FormatDef[] => FORMATS.filter((f) => f.kinds.includes(kind));

export type ExportGroupId = 'video' | 'images' | 'documents';

/** How the Export menu groups them, in the order it shows them. */
const GROUPS: readonly { readonly id: ExportGroupId; readonly formats: readonly FormatId[] }[] = [
  { id: 'video', formats: ['mp4', 'hevc', 'mov', 'webm', 'gif'] },
  { id: 'images', formats: ['png', 'poster'] },
  { id: 'documents', formats: ['pdf', 'html'] },
];

export interface ExportGroup {
  readonly id: ExportGroupId;
  readonly formats: readonly FormatDef[];
}

/** The groups with only what `kind` can export; a group with nothing is left out. */
export function groupedFormats(kind: Kind): ExportGroup[] {
  const offered = formatsFor(kind);
  return GROUPS.map((g) => ({
    id: g.id,
    formats: g.formats.flatMap((id) => offered.filter((f) => f.id === id)),
  })).filter((g) => g.formats.length > 0);
}

export interface ExportJob {
  readonly job: string;
  readonly slug: string;
  /** Unknown only for the instant a job's end is heard before its start. */
  readonly format: FormatId | undefined;
  readonly state: 'working' | 'done' | 'failed';
  /** 0..1 as the deacon last said it. Video renders only report their ends. */
  readonly fraction: number;
  readonly paths: readonly string[];
  readonly error?: string;
}

export interface ExportsState {
  readonly jobs: readonly ExportJob[];
}

export const noExports: ExportsState = { jobs: [] };

export type ExportEvent =
  | { readonly type: 'started'; readonly job: string; readonly slug: string; readonly format: FormatId }
  | { readonly type: 'progress'; readonly job: string; readonly slug: string; readonly fraction: number }
  | {
      readonly type: 'done';
      readonly job: string;
      readonly slug: string;
      readonly paths?: readonly string[];
      readonly error?: string;
    };

const MAX_KEPT = 20;

const born = (event: ExportEvent, format: FormatId | undefined): ExportJob => ({
  job: event.job, slug: event.slug, format, state: 'working', fraction: 0, paths: [],
});

function advanceJob(j: ExportJob, event: ExportEvent): ExportJob {
  if (event.type === 'started') return { ...j, format: event.format };
  if (event.type === 'progress') {
    // Never backwards, and a finished job stays finished.
    return j.state === 'working' ? { ...j, fraction: Math.min(1, Math.max(j.fraction, event.fraction)) } : j;
  }
  if (j.state !== 'working') return j;
  return event.error === undefined
    ? { ...j, state: 'done', fraction: 1, paths: event.paths ?? [] }
    : { ...j, state: 'failed', error: event.error };
}

/** An event for a job the page has not met creates it. The reply that names a
 * job and the lines about it travel separately, so a fast job's progress or
 * its end can be heard first; dropping those left the job spinning for good.
 * The `started` line that follows only names the format. */
export function reduceExports(state: ExportsState, event: ExportEvent): ExportsState {
  const mine = (j: ExportJob) => j.job === event.job && j.slug === event.slug;
  if (!state.jobs.some(mine)) {
    const fresh = born(event, event.type === 'started' ? event.format : undefined);
    const jobs = [event.type === 'started' ? fresh : advanceJob(fresh, event), ...state.jobs];
    return { jobs: jobs.slice(0, MAX_KEPT) };
  }
  return { jobs: state.jobs.map((j) => (mine(j) ? advanceJob(j, event) : j)) };
}

export const jobsFor = (state: ExportsState, slug: string): readonly ExportJob[] =>
  state.jobs.filter((j) => j.slug === slug);

/** True while a job of this format is still working: its button waits. */
export const isRunning = (jobs: readonly ExportJob[], format: FormatId): boolean =>
  jobs.some((j) => j.format === format && j.state === 'working');

/** The file name at the end of a path from either kind of system. */
export const fileName = (path: string): string => path.split(/[\\/]/).pop() ?? path;

/** A file name as [what may be cut, what must show]: the tail is the export's
 * date-time stamp and format (`20261120-101500.mp4`), or just the format. The
 * row truncates the head, so the part that tells two exports apart stays. */
export function fileNameParts(name: string): [string, string] {
  const tail = /\d{8}-\d{6}\.[^.]+$/.exec(name) ?? /\.[^.]+$/.exec(name);
  return tail === null ? [name, ''] : [name.slice(0, tail.index), tail[0]];
}

/** Reads a `create.export.*` notification into an event, or nothing. */
export function toExportEvent(method: string, p: Record<string, unknown>): ExportEvent | undefined {
  const [job, slug] = [p.job, p.slug];
  if (typeof job !== 'string' || typeof slug !== 'string') return undefined;
  if (method === 'create.export.progress' && typeof p.fraction === 'number') {
    return { type: 'progress', job, slug, fraction: p.fraction };
  }
  if (method !== 'create.export.done') return undefined;
  if (typeof p.error === 'string') return { type: 'done', job, slug, error: p.error };
  const paths = Array.isArray(p.paths) ? p.paths.filter((x): x is string => typeof x === 'string') : [];
  return { type: 'done', job, slug, paths };
}
