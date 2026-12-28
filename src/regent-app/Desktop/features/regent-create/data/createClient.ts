// The Create page's side of the deacon: create.* and the few calls around
// them. Each returns a Result, never throws; a reply that does not look right
// is an error, not a half-filled object.
import { deaconRequest } from '@/shared/infrastructure/rpc/client';
import { subscribe } from '@/shared/state/deaconBus';
import { type Result, err, failure, ok } from '@/shared/kernel/result';
import type { Failure } from '@/shared/kernel/result';
import { type ExportEvent, type FormatDef, toExportEvent, wireOf } from '@/features/regent-create/domain/exports';
import {
  type ProjectDetail,
  type ProjectSummary,
  parseDetail,
  parseList,
} from '@/features/regent-create/domain/project';

export interface CreateClient {
  readonly list: () => Promise<Result<ProjectSummary[], Failure>>;
  readonly get: (slug: string) => Promise<Result<ProjectDetail, Failure>>;
  readonly restore: (slug: string, version: number) => Promise<Result<ProjectDetail, Failure>>;
  /** Starts an export; its progress and end arrive through `onExport`. */
  readonly startExport: (slug: string, format: FormatDef) => Promise<Result<string, Failure>>;
  readonly onExport: (handler: (event: ExportEvent) => void) => () => void;
  /** The real file behind one of a project's exports, to show in its folder. */
  readonly exportPath: (slug: string, name: string) => Promise<Result<string, Failure>>;
}

const bad = (what: string): Failure => failure('shape', `the agent sent an unreadable ${what}`);

export function createClient(): CreateClient {
  const detail = async (method: string, params: Record<string, unknown>): Promise<Result<ProjectDetail, Failure>> => {
    const reply = await deaconRequest(method, params);
    if (!reply.ok) return reply;
    const parsed = parseDetail(reply.value);
    return parsed === undefined ? err(bad('project')) : ok(parsed);
  };
  return {
    async list() {
      const reply = await deaconRequest('create.list', { include_archived: true });
      return reply.ok ? ok(parseList(reply.value)) : reply;
    },
    get: (slug) => detail('create.get', { slug }),
    restore: (slug, version) => detail('create.restore', { slug, version }),
    async startExport(slug, format) {
      const reply = await deaconRequest<{ job?: unknown }>('create.export', { slug, ...wireOf(format) });
      if (!reply.ok) return reply;
      return typeof reply.value?.job === 'string' ? ok(reply.value.job) : err(bad('export reply'));
    },
    onExport(handler) {
      const forward = (method: string) =>
        subscribe({ method }, (e) => {
          const event = toExportEvent(e.method, e.params);
          if (event !== undefined) handler(event);
        });
      const stops = [forward('create.export.progress'), forward('create.export.done')];
      return () => stops.forEach((stop) => stop());
    },
    async exportPath(slug, name) {
      const reply = await deaconRequest<{ abs?: unknown }>('artifacts.get', { path: `create/${slug}/exports/${name}` });
      if (!reply.ok) return reply;
      return typeof reply.value?.abs === 'string' ? ok(reply.value.abs) : err(bad('file'));
    },
  };
}

export const manageProject: import('../domain/project').ManageProject = async (slug, action) => {
  const result = action === 'delete'
    ? await deaconRequest('create.delete', { slug, confirm_slug: slug })
    : await deaconRequest('create.archive', { slug, archived: action === 'archive' });
  return result.ok ? undefined : result.error.message;
};
