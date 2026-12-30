'use client';
// The coding panel's data layer: workspace root, a lazily-expanded file tree,
// the open file's buffer, and git status/actions. Thin glue over deaconRequest
// — all shaping lives in domain/workspaceModel.ts, which is where the tests are.
import { useCallback, useEffect, useRef, useState } from 'react';
import { deaconRequest } from '@/shared/infrastructure/rpc/client';
import { setOpenFile } from '@/shared/state/openFile';
import { type GitStatus, readOutcome, toGitStatus } from '@/features/workspace/domain/workspaceModel';
import { type Buffer, deskOf, leave, type OpenFile, opened, UnsavedEdits, written } from '@/features/workspace/domain/unsavedEdits';
import { holdIndicator, same } from '@/features/workspace/viewmodels/useFileTree';

export { useFileTree } from '@/features/workspace/viewmodels/useFileTree';

/** `epoch` refetches after a rebind: the session id stays the same, so
 * nothing else would tell this the root moved. */
export function useWorkspaceRoot(sessionId: string | undefined, epoch = 0) {
  const [root, setRoot] = useState<string>();
  const [isDefault, setIsDefault] = useState(true);

  useEffect(() => {
    if (sessionId === undefined) {
      setRoot(undefined);
      return;
    }
    let alive = true;
    void deaconRequest('workspace.get', { session_id: sessionId }).then((result) => {
      if (!alive || !result.ok) return;
      const value = result.value as { root?: string; is_default?: boolean };
      setRoot(value?.root);
      setIsDefault(value?.is_default !== false);
    });
    return () => {
      alive = false;
    };
  }, [sessionId, epoch]);

  return { root, isDefault };
}

export function useOpenFile(sessionId: string | undefined, root?: string) {
  const [file, setFile] = useState<OpenFile>();
  const [draft, setDraft] = useState('');
  const [error, setError] = useState<string>();
  const [saving, setSaving] = useState(false);
  // In flight for `open`. Without it the editor pane kept showing "Select a
  // file to edit." for the whole read, so clicking a file in a big repo looked
  // like the click had missed. Carries the path, not just a boolean, so the
  // placeholder can name what it is loading.
  const [opening, setOpening] = useState<string>();
  // Opened but not showable (a PDF): still the chat's context (readOutcome).
  const [unshowable, setUnshowable] = useState<string>();
  // A panel closed while a file was still loading must not put it on the chip.
  const alive = useRef(true);
  // Edits not saved yet wait here while another file is open.
  const unsaved = useRef(new UnsavedEdits());
  const asked = useRef(false);
  const shown = useRef<Buffer>(undefined);
  shown.current = file && { file, draft };
  useEffect(() => {
    alive.current = true;
    return () => {
      alive.current = false;
    };
  }, []);

  const open = useCallback(
    async (path: string) => {
      if (sessionId === undefined) return;
      asked.current = true;
      // Already open with edits not saved: a second tap must not read over them.
      if (path === file?.path && draft !== file.text) {
        setOpenFile(path);
        return;
      }
      const waiting = unsaved.current.take(path);
      if (waiting !== undefined) {
        unsaved.current.keep(shown.current);
        setError(undefined);
        setUnshowable(undefined);
        setOpenFile(path);
        // With the revision they were made on, so saving over a newer file is refused.
        setFile(waiting.file);
        setDraft(waiting.draft);
        return;
      }
      setOpening(path);
      const startedAt = Date.now();
      const result = await deaconRequest('workspace.read', { session_id: sessionId, path });
      // Only where the indicator showed at all (QUICK_MS): no flash.
      await holdIndicator(startedAt);
      if (!alive.current) return;
      setOpening(undefined);
      if (!result.ok) {
        setError(result.error.message);
        return;
      }
      const read = readOutcome(path, result.value);
      unsaved.current.keep(shown.current);
      setError(undefined);
      // Every tap, not only a change of file: this one may be on the chip's ×.
      setOpenFile(path);
      if ('unshowable' in read) {
        setFile(undefined);
        setUnshowable(read.unshowable);
        return;
      }
      setUnshowable(undefined);
      setFile(read.file);
      setDraft(read.file.text);
    },
    [sessionId, file, draft],
  );

  // Closed and opened again, the editor is as it was, edits not saved included.
  // Unless something was asked for first, such as a file in the chat.
  const latest = useRef(open);
  latest.current = open;
  useEffect(() => {
    if (sessionId === undefined || root === undefined) return;
    const desk = deskOf(sessionId, root);
    unsaved.current = desk.edits;
    desk.shown = () => shown.current;
    if (desk.open !== undefined && !asked.current) void latest.current(desk.open);
    return () => leave(desk, shown.current);
  }, [sessionId, root]);

  const save = useCallback(async (): Promise<boolean> => {
    if (sessionId === undefined || file === undefined) return false;
    setSaving(true);
    const result = await deaconRequest('workspace.write', {
      session_id: sessionId,
      path: file.path,
      content: written(file, draft),
      rev: file.rev,
    });
    setSaving(false);
    if (!result.ok) {
      // Includes the stale-rev refusal: the file moved under the editor (a
      // code task edited it), so the user is told rather than silently
      // clobbering the newer content.
      setError(result.error.message);
      return false;
    }
    const value = result.value as { rev?: string };
    setFile({ ...file, text: draft, rev: value?.rev ?? '' });
    setError(undefined);
    return true;
  }, [sessionId, file, draft]);

  const dirty = file !== undefined && draft !== file.text;

  /** Pick up an external edit (the agent, or another editor) WITHOUT
   * clobbering unsaved work: a dirty buffer is left alone, and the save path's
   * revision check still refuses to overwrite the newer file. */
  const reloadIfClean = useCallback(async () => {
    if (sessionId === undefined || file === undefined || dirty) return;
    const result = await deaconRequest('workspace.read', {
      session_id: sessionId,
      path: file.path,
    });
    if (!result.ok) return;
    const value = result.value as { text?: string; rev?: string };
    if (typeof value?.text !== 'string' || value.rev === file.rev) return;
    const now = opened(file.path, value.text, value.rev ?? '');
    setFile(now);
    setDraft(now.text);
  }, [sessionId, file, dirty]);

  return {
    file,
    unshowable,
    draft,
    setDraft,
    open,
    save,
    dirty,
    saving,
    opening,
    error,
    reloadIfClean,
    clearError: () => setError(undefined),
  };
}

export function useGit(sessionId: string | undefined) {
  const [status, setStatus] = useState<GitStatus>();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string>();
  // Why the last look at git failed. It goes by itself when the next one works.
  const [unread, setUnread] = useState<string>();

  const looking = useRef(0);

  const refresh = useCallback(async () => {
    if (sessionId === undefined) return;
    looking.current += 1;
    const result = await deaconRequest('git.status', { session_id: sessionId });
    looking.current -= 1;
    setUnread(result.ok ? undefined : result.error.message);
    if (!result.ok) return;
    const now = toGitStatus(result.value);
    setStatus((was) => (same(was, now) ? was : now)); // asked every few seconds
  }, [sessionId]);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  /** For the timer: never a second question before the first is answered, as
   * git can take its time in a big folder. */
  const poll = useCallback(() => {
    if (looking.current === 0) void refresh();
  }, [refresh]);

  const run = useCallback(
    async (method: string, params: Record<string, unknown>): Promise<boolean> => {
      if (sessionId === undefined) return false;
      setBusy(true);
      const result = await deaconRequest(method, { session_id: sessionId, ...params });
      setBusy(false);
      if (!result.ok) {
        // Surfaced verbatim: git's own "no upstream" / auth / conflict text
        // names the command that fixes it.
        setError(result.error.message);
        return false;
      }
      setError(undefined);
      await refresh();
      return true;
    },
    [sessionId, refresh],
  );

  return {
    status,
    busy,
    error,
    unread,
    refresh,
    poll,
    clearError: () => setError(undefined),
    commit: (message: string) => run('git.commit', { message }),
    push: () => run('git.push', {}),
  };
}
