// Pure mapping helpers for chat events and stored history rows — parsing tool
// arg/result summaries into transcript disclosures, and staging attachments.
import { t } from '@/shared/i18n/t';
import { patchedFiles } from '@/shared/ui/CodeLines';
import { isInner } from '@/shared/ui/toolName';
import { deaconRequest } from '@/shared/infrastructure/rpc/client';
import type { Questionnaire } from '@/shared/kernel/questionnaire';
import type { DeaconEvent } from '@/shared/state/deaconBus';
import { splitPromptDecorations } from '@/shared/kernel/promptDecorations';
import {
  type ChatEvent,
  lines,
  type MadeFile,
  type ToolCodeDetail,
  type TranscriptItem,
} from '@/shared/kernel/transcript';

/** Cursor-style disclosure from a tool's args: the path being touched, or the
 * command being run. Summaries are truncated at 500 chars server-side, so the
 * JSON may not parse for huge inputs — undefined then, never a throw. */
export function detailFromArgs(name: string, argsSummary: unknown): string | undefined {
  if (typeof argsSummary !== 'string') return undefined;
  try {
    const a = JSON.parse(argsSummary) as Record<string, unknown>;
    if (name === 'terminal' && typeof a.command === 'string') return `$ ${a.command}`;
    if (typeof a.path === 'string') return a.path;
    // Regent's own switchboard: eight rows that say "regent" say nothing.
    if (name === 'regent' && typeof a.method === 'string') {
      const p = Object(a.params) as Record<string, unknown>;
      return [a.method, ...['title', 'name', 'id', 'path', 'query'].map((key) => p[key])].filter((part) => typeof part === 'string').slice(0, 2).join(' ');
    }
    if (typeof a.action === 'string') return [a.action, a.title ?? a.id].filter((part) => typeof part === 'string').join(' ');
    for (const key of ['query', 'url', 'name', 'title']) if (typeof a[key] === 'string') return a[key];
  } catch {
    return undefined;
  }
  return undefined;
}

const patched = (patch: unknown): string | undefined =>
  typeof patch === 'string' ? patchedFiles(patch).join(' · ') || undefined : undefined;

/** The same for a `tool.start` event. One that starts agents says how many. */
export function detailFromStart(p: Record<string, unknown>): string | undefined {
  if (typeof p.agents === 'number') return t().chat.agents(p.agents);
  const files = patched((p.args_detail as { patch?: unknown } | null | undefined)?.patch);
  if (files !== undefined) return files;
  return typeof p.tool === 'string' ? detailFromArgs(p.tool, p.args_summary) : undefined;
}

/** What a session asks, as the chat shows it. `session`: the one that asks,
 * when it isn't the chat's own. */
export function askedFrom({ method, params: p }: DeaconEvent, session?: string): ChatEvent | undefined {
  const from = session === undefined ? {} : { session };
  if (method === 'approval.request') {
    const words = (key: string) => (typeof p[key] === 'string' ? (p[key] as string) : '');
    const card = typeof p.card === 'string' ? { card: p.card } : {};
    return { type: 'approval', tool: words('tool') || '?', action: words('action'), reason: words('reason'), ...card, ...from };
  }
  if (method === 'question.request' && p.questionnaire !== null && typeof p.questionnaire === 'object') {
    return { type: 'question', questionnaire: p.questionnaire as Questionnaire, ...from };
  }
  return undefined;
}

export function codeFromArgs(value: unknown): ToolCodeDetail | undefined {
  if (typeof value !== 'object' || value === null) return undefined;
  const raw = value as Record<string, unknown>;
  if (raw.kind !== 'replace' && raw.kind !== 'write' && raw.kind !== 'patch') return undefined;
  const optional = (key: string): string | undefined =>
    typeof raw[key] === 'string' ? (raw[key] as string) : undefined;
  return {
    kind: raw.kind,
    path: optional('path'),
    before: optional('before'),
    after: optional('after'),
    patch: optional('patch'),
  };
}

/** Result-side disclosure: resolved path, line stats, a patch's file list —
 * or, on failure, the actual error text (clipped): a red icon alone tells the
 * user nothing about WHAT failed. */
export function detailFromResult(
  resultSummary: unknown,
): { detail?: string; adds?: number; dels?: number; exit?: number } {
  if (typeof resultSummary !== 'string') return {};
  try {
    // What a command or a file said stands under one line about it.
    const about = resultSummary.startsWith('{') ? resultSummary.split('\n', 1)[0] : resultSummary;
    const r = JSON.parse(about) as Record<string, unknown>;
    if (typeof r.error === 'string' && r.error !== '') {
      return { detail: clip(r.error, 160) };
    }
    // The file a tool made: `path` (render_video, edit_video), `file`
    // (send_file), `created` (create_document), `paths` (export_project).
    const single = [r.path, r.file, r.created].find((v): v is string => typeof v === 'string');
    const list = Array.isArray(r.applied) ? r.applied : Array.isArray(r.paths) ? r.paths : undefined;
    const detail =
      single ?? list?.filter((p): p is string => typeof p === 'string').join(' · ');
    const adds = typeof r.lines_added === 'number' ? r.lines_added : undefined;
    const dels = typeof r.lines_removed === 'number' ? r.lines_removed : undefined;
    const exit = typeof r.exit_code === 'number' && r.exit_code !== 0 ? { exit: r.exit_code } : {};
    return { detail, ...(adds === undefined ? {} : { adds }), ...(dels === undefined ? {} : { dels }), ...exit };
  } catch {
    return {};
  }
}

export const clip = (text: string, max: number): string =>
  text.length > max ? `${text.slice(0, max)}…` : text;

/** Base64 a File for `attachment.put` (deacon caps decoded size at 20 MB). */
export async function fileToBase64(file: File): Promise<string> {
  const bytes = new Uint8Array(await file.arrayBuffer());
  let binary = '';
  for (let i = 0; i < bytes.length; i++) binary += String.fromCharCode(bytes[i]);
  return btoa(binary);
}

/**
 * Stage attachments BEFORE the turn: each returns a path under
 * $REGENT_HOME/attachments that prompt.submit references. Returns the staged
 * paths, or the upload error to report (never a silent send); `null` paths
 * mean the caller went away (`isAlive` false) — abort with no dispatch.
 */
export async function stageAttachments(
  sessionId: string,
  attachments: readonly File[],
  isAlive: () => boolean,
  /** Files an earlier message staged: they go out again after the new ones. */
  onDisk: readonly string[] = [],
): Promise<{ paths: string[] } | { error: string } | null> {
  const paths: string[] = [];
  for (const file of attachments) {
    const put = await deaconRequest<{ path?: string }>('attachment.put', {
      session_id: sessionId,
      name: file.name,
      mime: file.type,
      data_base64: await fileToBase64(file),
    });
    if (!isAlive()) return null;
    if (!put.ok) return { error: put.error.message };
    if (typeof put.value?.path === 'string') paths.push(put.value.path);
  }
  return { paths: [...paths, ...onDisk] };
}

/** A stored call, told as its live events were. An older engine sends less. */
interface StoredCall {
  readonly name?: string;
  readonly args_detail?: unknown;
  readonly args_summary?: string;
  readonly is_error?: boolean;
  readonly result_summary?: string | null;
  /** What a coding task did. */
  readonly steps?: readonly StoredCall[];
}

function stepsOf(call: StoredCall): TranscriptItem[] {
  if (typeof call.name !== 'string' || isInner(call.name)) return [];
  const [start, code] = [detailFromStart({ ...call, tool: call.name }), codeFromArgs(call.args_detail)];
  const came = detailFromResult(call.result_summary);
  const step: TranscriptItem = {
    kind: 'tool', name: call.name, done: true, isError: call.is_error, code, adds: lines(code, '+'), dels: lines(code, '-'), ...came,
    detail: came.detail ?? start ?? code?.path,
  };
  return [step, ...(call.steps ?? []).flatMap(stepsOf)];
}

export interface HistoryRow {
  readonly role?: string;
  readonly text?: string;
  readonly reasoning?: string | null;
  readonly reasoning_ms?: number | null;
  readonly tool_calls?: readonly string[];
  readonly tool_call_details?: readonly StoredCall[];
  readonly made?: unknown;
  /** Set when `text` is only the start of the answer: who stopped it. */
  readonly stopped?: 'user' | 'broke' | null;
}

/** The engine's list of what a turn made; an older engine sends none. */
export function madeFiles(value: unknown): readonly MadeFile[] | undefined {
  if (!Array.isArray(value)) return undefined;
  const files = value.flatMap((v: Partial<MadeFile> | null): MadeFile[] =>
    typeof v?.name === 'string' && typeof v.rel === 'string'
      ? [{ name: v.name, rel: v.rel, bytes: typeof v.bytes === 'number' ? v.bytes : 0, kind: v.kind === 'text' || v.kind === 'image' ? v.kind : 'other' }]
      : [],
  );
  return files.length > 0 ? files : undefined;
}

/** One stored row → transcript items (thinking → text → tool rows). */
/** Opening of the backend's stopped-turn placeholders (regent-kernel's
 * `NO_REPLY` and the interrupt variant): matched on the words they share. */
const NO_REPLY_PREFIX = '(no reply';

export function rowToItems(m: HistoryRow): TranscriptItem[] {
  const items: TranscriptItem[] = [];
  if (m.role !== 'user' && m.role !== 'assistant') return items;
  if (typeof m.reasoning === 'string' && m.reasoning !== '') {
    const ms = typeof m.reasoning_ms === 'number' ? { ms: m.reasoning_ms } : {};
    items.push({ kind: 'thinking', text: m.reasoning, ...ms });
  }
  // Tool calls run BEFORE the text of the same stored row lands — keep
  // chronological order when re-rendering.
  const detailed = m.tool_call_details ?? [];
  if (detailed.length > 0) {
    items.push(...detailed.flatMap(stepsOf));
  } else {
    for (const name of m.tool_calls ?? []) {
      if (typeof name === 'string' && !isInner(name)) items.push({ kind: 'tool', name, done: true });
    }
  }
  if (typeof m.text === 'string' && m.text !== '') {
    if (m.role === 'user') {
      // The stored text carries the deacon's own decorations (attachment refs,
      // the editor-context note) — lift them into chips so the bubble shows
      // what the user typed, not the plumbing that rode with it.
      const { text, attachments, context } = splitPromptDecorations(m.text);
      if (text === '' && attachments.length === 0) return items; // Regent spoke up by himself
      items.push({
        kind: 'user',
        text,
        ...(attachments.length > 0 ? { attachments } : {}),
        ...(context === undefined ? {} : { context }),
      });
    } else if (m.text.startsWith(NO_REPLY_PREFIX)) {
      // A stopped turn stores a short assistant note in place of the answer it
      // never gave, so the QUESTION stays in the model's context (barging in
      // used to delete it). It is bookkeeping, not something Regent said —
      // replay it as the same quiet line the live turn ended on.
      const s = t().chat;
      items.push({ kind: 'notice', text: m.text.includes('interrupted') ? s.composer.stopped : s.turn.noAnswer, tone: 'ok' });
    } else {
      const made = madeFiles(m.made);
      items.push({ kind: 'assistant', text: m.text, streaming: false, ...(made === undefined ? {} : { made }) });
      if (typeof m.stopped === 'string') {
        items.push({ kind: 'notice', text: m.stopped === 'user' ? t().chat.composer.stopped : t().chat.turn.brokeOff, tone: 'ok' });
      }
    }
  }
  return items;
}
