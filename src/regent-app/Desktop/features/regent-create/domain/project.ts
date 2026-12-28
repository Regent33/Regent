// A Create project as the page sees it, read from the deacon's create.list /
// create.get replies. Everything arriving from the wire is checked here: an
// unknown kind or a missing field drops the row, it never reaches a component.
export type Kind = 'motion' | 'mockup' | 'prototype';
export const KINDS: readonly Kind[] = ['motion', 'mockup', 'prototype'];

export const SLUG = /^[a-z0-9-]{1,48}$/;

export type ManageProject = (slug: string, action: 'archive' | 'restore' | 'delete') => Promise<string | undefined>;

export interface ProjectSummary {
  readonly archived?: boolean;
  readonly slug: string;
  readonly title: string;
  readonly kind: Kind;
  readonly width: number;
  readonly height: number;
  /** The number the folder holds now: 1 for a new project. */
  readonly version: number;
  /** A motion's frame rate and length; screens have neither. */
  readonly fps?: number;
  readonly durationS?: number;
  readonly updatedMs: number;
}

export interface ExportFile {
  readonly name: string;
  readonly bytes: number;
  readonly modifiedMs: number;
}

/** One soundtrack file of a motion, as composition.json lists it. */
export interface AudioCue {
  /** Relative to the project folder, never climbing out. */
  readonly file: string;
  readonly startS: number;
  readonly fromS: number;
  readonly toS?: number;
  readonly volume: number;
  readonly loop: boolean;
}

/** The rows that are real tracks inside the folder; the rest are dropped. */
function parseAudio(value: unknown): AudioCue[] {
  return (Array.isArray(value) ? value : []).flatMap((a): AudioCue[] => {
    const t = a as Record<string, unknown>;
    const file = t?.file;
    if (typeof file !== 'string' || file === '' || file.split(/[\\/]/).some((p) => p === '..' || p === '')) return [];
    const toS = num(t.to_s);
    return [{
      file,
      startS: num(t.start_s) ?? 0,
      fromS: num(t.from_s) ?? 0,
      ...(toS === undefined ? {} : { toS }),
      volume: num(t.volume) ?? 1,
      loop: t.loop === true,
    }];
  });
}

export interface ProjectDetail extends ProjectSummary {
  /** A motion's soundtrack, when it has one. */
  readonly audio?: readonly AudioCue[];
  /** Saved earlier versions, oldest first. */
  readonly versions: readonly number[];
  /** Newest first. */
  readonly exports: readonly ExportFile[];
  /** The write that made this version came back with warnings: a motion off
   * its timeline (one-shot code, or a long stretch where nothing changes), or
   * a prototype with controls that do nothing. */
  readonly offTimeline?: true;
}

const isKind = (v: unknown): v is Kind => typeof v === 'string' && (KINDS as readonly string[]).includes(v);
const num = (v: unknown): number | undefined => (typeof v === 'number' && Number.isFinite(v) ? v : undefined);

export function parseSummary(value: unknown): ProjectSummary | undefined {
  if (typeof value !== 'object' || value === null) return undefined;
  const v = value as Record<string, unknown>;
  const [width, height, version] = [num(v.width), num(v.height), num(v.version)];
  if (typeof v.slug !== 'string' || !SLUG.test(v.slug) || !isKind(v.kind)) return undefined;
  if (width === undefined || height === undefined || version === undefined) return undefined;
  return {
    slug: v.slug,
    title: typeof v.title === 'string' && v.title !== '' ? v.title : v.slug,
    kind: v.kind,
    width,
    height,
    version,
    ...(num(v.fps) === undefined ? {} : { fps: num(v.fps) }),
    ...(num(v.duration_s) === undefined ? {} : { durationS: num(v.duration_s) }),
    ...(v.archived === true ? { archived: true } : {}),
    updatedMs: num(v.updated_ms) ?? 0,
  };
}

export function parseDetail(value: unknown): ProjectDetail | undefined {
  const summary = parseSummary(value);
  if (summary === undefined) return undefined;
  const v = value as Record<string, unknown>;
  const versions = Array.isArray(v.versions) ? v.versions.filter((n): n is number => typeof n === 'number') : [];
  const exports = (Array.isArray(v.exports) ? v.exports : []).flatMap((e): ExportFile[] => {
    const f = e as Record<string, unknown>;
    if (typeof f?.name !== 'string' || f.name === '') return [];
    return [{ name: f.name, bytes: num(f.bytes) ?? 0, modifiedMs: num(f.modified_ms) ?? 0 }];
  });
  const warned = Array.isArray(v.warnings) && v.warnings.some((w) => typeof w === 'string');
  const audio = parseAudio(v.audio);
  return {
    ...summary,
    versions,
    exports,
    ...(warned ? { offTimeline: true as const } : {}),
    ...(audio.length > 0 ? { audio } : {}),
  };
}

export function parseList(value: unknown): ProjectSummary[] {
  return Array.isArray(value) ? value.flatMap((row) => parseSummary(row) ?? []) : [];
}

/** The slug at the start of a `create_project` result. The deacon sends that
 * result cut to a short preview, so only its first key can be relied on, and
 * the tool puts the slug there for exactly this. Anchored: a slug quoted
 * somewhere inside an error message does not count. */
export function slugFromResult(summary: unknown): string | undefined {
  if (typeof summary !== 'string') return undefined;
  const match = /^\s*\{\s*"slug"\s*:\s*"([a-z0-9-]{1,48})"/.exec(summary);
  return match?.[1];
}

interface ToolDone {
  readonly method: string;
  readonly params: Record<string, unknown>;
}

/** A successful `create_project` for `slug`, from any session: the open page
 * refreshes on it, whoever made the edit (the main chat, a second window). */
export function isEditOf(event: ToolDone, slug: string | undefined): boolean {
  const p = event.params;
  if (slug === undefined || event.method !== 'tool.complete') return false;
  if (p.tool !== 'create_project' || p.is_error === true) return false;
  return slugFromResult(p.result_summary) === slug;
}

/** Newest first, without changing the list it is given. */
export const byRecent = (rows: readonly ProjectSummary[]): ProjectSummary[] =>
  [...rows].sort((a, b) => b.updatedMs - a.updatedMs);

/** Viewport presets for the preview. `0` x `0` is the project's own size. */
export const SIZE_PRESETS = [
  { id: 'own', width: 0, height: 0 },
  { id: '1080p', width: 1920, height: 1080 },
  { id: '4k', width: 3840, height: 2160 },
  { id: 'vertical', width: 1080, height: 1920 },
  { id: 'square', width: 1080, height: 1080 },
] as const;
export type SizePresetId = (typeof SIZE_PRESETS)[number]['id'] | 'custom';

/** A custom size is kept even and inside what a render accepts. */
export function clampSize(width: number, height: number): { width: number; height: number } {
  const fit = (n: number) => Math.min(3840, Math.max(16, Math.round(n / 2) * 2));
  return { width: fit(width), height: fit(height) };
}
