'use client';
// The coding panel: file tree + editor + git actions, collapsed by default.
// Saving waits while the session works, so a manual edit can't race a code task
// in the same tree; the write RPC's own revision check is the real backstop (a
// stale buffer is refused, not merged). A commit only records what is there.
import { lazy, Suspense, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { open as openFolderDialog } from '@tauri-apps/plugin-dialog';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ErrorState } from '@/shared/ui/ErrorState';
import { Loader } from '@/shared/ui/Loader';
import { Pane } from '@/shared/ui/Overlay';
import { BottomPanel } from '@/features/workspace/presentation/BottomPanel';
import { TerminalTab } from '@/features/workspace/presentation/TerminalTab';
import { OutputTab } from '@/features/workspace/presentation/OutputTab';
import { DebugConsole } from '@/features/workspace/presentation/DebugConsole';
import { EditorSkeleton } from '@/features/workspace/presentation/EditorSkeleton';
import { TreeSkeleton } from '@/features/workspace/presentation/TreeSkeleton';
import { NewFileIcon, NewFolderIcon, RefreshIcon } from '@/shared/ui/icons';
import { Markdown } from '@/shared/ui/Markdown';
import {
  clearEditorContext,
  setOpenFile,
  setOpenSelection,
  setSelectedFolder,
} from '@/shared/state/openFile';
import { useBottomPanel } from '@/features/workspace/viewmodels/useBottomPanel';
import { useDragSize } from '@/shared/ui/useDragSize';
import { PANEL_MAX, PANEL_MIN, usePanelRoom } from '@/features/workspace/viewmodels/usePanelRoom';
import { useExplorerReveal, useOpenBeside } from '@/features/workspace/viewmodels/useExplorerReveal';
import {
  isSaveShortcut,
  languageForPath,
  sessionFolders,
} from '@/features/workspace/domain/workspaceModel';
import { FileTree } from '@/features/workspace/presentation/FileTree';
import { ChangesView } from '@/features/workspace/presentation/ChangesView';
import { treeMarks } from '@/features/workspace/domain/gitMarks';
import { GitToolbar } from '@/features/workspace/presentation/GitToolbar';
import { WorkspaceHeader } from '@/features/workspace/presentation/WorkspaceHeader';
import {
  useFileTree,
  useGit,
  useOpenFile,
  useWorkspaceRoot,
} from '@/features/workspace/viewmodels/useWorkspace';

// Monaco is multiple MB. Loaded only when the panel is open AND a file is
// picked, mirroring how ButlerView is code-split — it never touches the
// initial chat bundle.
const loadEditor = () => import('@/features/workspace/presentation/CodeEditor');
const CodeEditor = lazy(() => loadEditor().then((m) => ({ default: m.CodeEditor })));
/** The panel has sprung in by now: fetching the editor costs its opening nothing. */
const EDITOR_AFTER_MS = 700;

interface WorkspacePanelProps {
  readonly sessionId: string | undefined;
  readonly busy: boolean;
  /** File paths this session's tools touched — the tree scopes the shared
   * sandbox down to the folders this conversation actually produced. */
  readonly touchedPaths: readonly string[];
  /** Open a folder INTO this session (`workspace.set` rebinds a live one).
   * Resolves to a message when it failed, `undefined` when it worked — a
   * discarded failure is what made picking a folder look like a no-op. */
  readonly onOpenFolder: (path: string) => Promise<string | undefined>;
  /** Owned by ChatView: maximizing HIDES the chat column, which only the
   * parent can do, so the flag and its toggle live up there. */
  readonly maximized: boolean;
  readonly onToggleMaximize: () => void;
  readonly onClose: () => void;
}

export function WorkspacePanel({
  sessionId,
  busy,
  touchedPaths,
  onOpenFolder,
  maximized,
  onToggleMaximize,
  onClose,
}: WorkspacePanelProps) {
  const s = t().workspace;
  const asideRef = useRef<HTMLElement>(null);
  // Never let the drag squeeze the chat into an unreadable ribbon. Maximize is
  // the way to give the panel the whole window; dragging keeps the chat alive.
  const room = usePanelRoom(asideRef);
  // Wide enough to read a file in, beside the list of files.
  const panel = useDragSize(520, PANEL_MIN, room, -1);
  // The tree can't eat the editor either.
  const split = useDragSize(180, 120, 520, 1);
  const { root, isDefault } = useWorkspaceRoot(sessionId);
  // Only the shared sandbox needs scoping — a folder the user opened is
  // already theirs, so it lists in full.
  const only = useMemo(
    () => (isDefault && root !== undefined ? sessionFolders(touchedPaths, root) : undefined),
    [isDefault, root, touchedPaths],
  );
  const tree = useFileTree(sessionId, only);
  const file = useOpenFile(sessionId, root);
  const git = useGit(sessionId);
  const marks = useMemo(() => treeMarks(git.status?.entries ?? [], git.status?.prefix ?? ''), [git.status]);
  const [creating, setCreating] = useState<{ kind: 'file' | 'dir'; name: string }>();
  // Markdown opens in the editor; this flips it to a rendered preview.
  const [preview, setPreview] = useState(false);
  const [showChanges, setShowChanges] = useState(false);
  // What the user last clicked in the tree — a folder counts. This is the
  // create target, so "new file" lands where they are pointing.
  const [selected, setSelected] = useState<{ path: string; isDir: boolean }>();
  // The same two for good, or every row of the tree would be drawn again.
  const openFile = useRef(file.open);
  openFile.current = file.open;
  const openRow = useCallback((path: string) => void openFile.current(path), []);
  const selectRow = useCallback((path: string, isDir: boolean) => {
    setSelected({ path, isDir });
    // Publish the folder so the agent can be told "we're working in here" even
    // when no file is open.
    setSelectedFolder(isDir ? path : undefined);
  }, []);
  useExplorerReveal(root, tree, setSelected); // a chat Ctrl+click lands here
  useOpenBeside((path) => {
    setShowChanges(false);
    setPreview(true); // asked for from the chat, so to read
    void file.open(path);
  });
  // Why a folder pick failed. Cleared on the next attempt, since pickFolder
  // assigns the fresh result unconditionally.
  const [openError, setOpenError] = useState<string>();
  // A folder rebind is in flight (see pickFolder).
  const [opening, setOpening] = useState(false);
  // Bottom panel state (open/height/available space + the Ctrl+` chord).
  const bottom = useBottomPanel(asideRef);
  const isMarkdown = file.file !== undefined && languageForPath(file.file.path) === 'markdown';

  /** Where a new file/folder lands, in the order a person would expect:
   * the folder they highlighted, else the folder of the file they highlighted,
   * else the folder of the file being edited, else the root. Previously only
   * the open file counted, so selecting a folder and hitting "new file" put it
   * somewhere else entirely. */
  const createParent = (): string => {
    if (selected?.isDir === true) return selected.path;
    const path = selected?.path ?? file.file?.path;
    if (path === undefined) return '';
    const slash = path.lastIndexOf('/');
    return slash === -1 ? '' : path.slice(0, slash);
  };

  // Keep the panel honest about disk. Files change underneath it constantly —
  // the agent edits during a turn, and the user may edit in another editor —
  // so the tree, git status, and a CLEAN open buffer re-sync on a timer.
  //
  // ponytail: polling, not a filesystem watcher. A watcher means a new Rust
  // dependency, a per-session watch lifecycle, debouncing, and an event
  // channel; a 3s poll of the levels already on screen is a few requests and
  // is indistinguishable at human speed. Swap to notify(5) if the request
  // volume ever shows up.
  useEffect(() => {
    const tick = () => {
      // Skip while hidden: a background window doesn't need fresh listings,
      // and this would otherwise poll forever behind another app.
      if (document.hidden) return;
      void tree.refresh();
      void file.reloadIfClean();
      git.poll();
    };
    const timer = setInterval(tick, 3000);
    return () => clearInterval(timer);
  }, [tree.refresh, git.poll, file.reloadIfClean]);

  // The first file then opens without waiting for the editor.
  useEffect(() => {
    const id = window.setTimeout(() => void loadEditor(), EDITOR_AFTER_MS);
    return () => window.clearTimeout(id);
  }, []);

  // Publish what the user is looking at, so the next chat turn can tell the
  // agent. Cleared when the panel closes — a file nobody can see isn't context.
  // A file the editor can't show (a PDF) still counts: it is what they tapped.
  const openPath = file.file?.path ?? file.unshowable;
  useEffect(() => {
    setOpenFile(openPath);
    return () => setOpenFile(undefined);
  }, [openPath]);

  // Panel gone → nothing on screen is context any more, so drop the folder
  // selection too. Unmount-only (empty deps) deliberately: the effect above
  // re-runs per open file, and clearing there would wipe a folder selection
  // every time the user opened a different document.
  useEffect(() => () => clearEditorContext(), []);

  // Ctrl/Cmd+S saves the open file. Capture phase so it beats the webview's
  // own save-page handling; only armed when a save is actually possible.
  const canSave = file.dirty && !busy && !file.saving;
  useEffect(() => {
    if (!canSave) return;
    const onKey = (e: KeyboardEvent) => {
      if (!isSaveShortcut(e)) return;
      e.preventDefault();
      void file.save().then((ok) => {
        if (ok) void git.refresh();
      });
    };
    window.addEventListener('keydown', onKey, { capture: true });
    return () => window.removeEventListener('keydown', onKey, { capture: true });
  }, [canSave, file, git]);

  const pickFolder = async () => {
    const picked = await openFolderDialog({ directory: true, multiple: false });
    if (typeof picked !== 'string') return;   // dialog dismissed — not a failure
    // The rebind canonicalizes the path and rebuilds the session's tool jail,
    // so there is a real wait here after the dialog closes. Unlabelled it looked
    // like the pick had been ignored. `finally`, so a throw can't wedge the
    // button disabled forever.
    setOpening(true);
    try {
      setOpenError(await onOpenFolder(picked));
    } finally {
      setOpening(false);
    }
  };

  return (
    <aside
      ref={asideRef}
      // A solid pane, so the paper's dots don't run behind the file names. What
      // you read stands on paper of its own, as in Settings.
      className={`pop-panel relative my-2 mr-2 flex flex-col rounded-2xl bg-(--solid-pane) shadow-[inset_0_0_0_1px_var(--stroke-tertiary),inset_0_1px_0_var(--edge),4px_0_0_4px_var(--paper),0_0_8px_8px_var(--paper)] ${
        maximized ? 'ml-2 min-w-0 flex-1' : 'shrink-0'
      }`}
      style={maximized ? undefined : { width: `${panel.size}px`, maxWidth: PANEL_MAX }}
    >
      {/* Left-edge drag handle. 4px wide but sits in its own column so it
          never overlaps the tree's scrollbar. */}
      {!maximized && (
        <div
          role="separator"
          aria-orientation="vertical"
          className="pull-edge -left-1"
          {...panel.handleProps}
        />
      )}
      <WorkspaceHeader
        root={root}
        isDefault={isDefault}
        sessionId={sessionId}
        opening={opening}
        onPickFolder={() => void pickFolder()}
        panelOpen={bottom.open}
        onTogglePanel={bottom.toggle}
        maximized={maximized}
        onToggleMaximize={onToggleMaximize}
        onClose={onClose}
      />

      <div className="flex min-h-0 flex-1">
        <div
          className="min-w-0 shrink-0 overflow-y-auto pb-1 pl-2"
          style={{ width: `${split.size}px` }}
        >
          {/* Explorer toolbar, VSCode's three: new file, new folder, refresh.
              Creating targets the open folder when there is one, so a file
              lands where the user is looking rather than at the root. */}
          <div className="mb-1 flex items-center gap-0.5 pl-1.5">
            <span className="flex-1 truncate text-xs font-[550] text-text-tertiary">
              {s.explorer}
            </span>
            <Button size="iconSm" variant="ghost" aria-label={s.newFile} title={s.newFile}
              onClick={() => setCreating({ kind: 'file', name: '' })}>
              <NewFileIcon className="size-3.5" />
            </Button>
            <Button size="iconSm" variant="ghost" aria-label={s.newFolder} title={s.newFolder}
              onClick={() => setCreating({ kind: 'dir', name: '' })}>
              <NewFolderIcon className="size-3.5" />
            </Button>
            <Button size="iconSm" variant="ghost" aria-label={s.refresh} title={s.refresh}
              onClick={() => void tree.refresh()}>
              <RefreshIcon className="size-3.5" />
            </Button>
          </div>
          {/* The row sits under the toolbar rather than inside the tree, so on
              its own it looks like it creates at the ROOT however deep the
              selected folder is. Naming the target is what makes it honest —
              the path is a live echo of createParent(). */}
          {creating !== undefined && (
            <div className="mb-1 flex items-center gap-1 rounded-md bg-well px-2 py-1 focus-within:shadow-[inset_0_0_0_1px_var(--accent)]">
              <span
                title={createParent() === '' ? '/' : `${createParent()}/`}
                className="max-w-[45%] shrink-0 truncate text-[11px] text-text-tertiary"
              >
                {createParent() === '' ? '/' : `${createParent().split('/').at(-1)}/`}
              </span>
              <input
                autoFocus
                value={creating.name}
                placeholder={creating.kind === 'dir' ? s.newFolderPlaceholder : s.newFilePlaceholder}
                className="min-w-0 flex-1 bg-transparent text-[12px] text-text-primary outline-none placeholder:text-text-tertiary"
                onChange={(e) => setCreating({ ...creating, name: e.target.value })}
                onBlur={() => setCreating(undefined)}
                onKeyDown={(e) => {
                  if (e.key === 'Escape') setCreating(undefined);
                  if (e.key !== 'Enter') return;
                  const name = creating.name.trim();
                  if (name === '') return setCreating(undefined);
                  const parent = createParent();
                  void tree.create(parent === '' ? name : `${parent}/${name}`, creating.kind);
                  setCreating(undefined);
                }}
              />
            </div>
          )}
          {openError !== undefined && <ErrorState compact description={openError} />}
          {tree.error !== undefined && <ErrorState compact description={tree.error} />}
          {/* Skeleton while the root lists, then the real tree fades in over
              it. A big repo takes a beat, and the panel used to sit blank and
              then snap — this keeps the whole load one continuous motion. */}
          {tree.loadingRoot ? (
            <TreeSkeleton label={s.loadingFolder} />
          ) : (
          <div className="motion-safe:animate-[fadeIn_200ms_var(--ease-pop)]">
          <FileTree
            levels={tree.levels}
            expanded={tree.expanded}
            marks={marks}
            openPath={file.file?.path}
            selectedPath={selected?.path}
            onToggle={tree.toggle}
            onOpen={openRow}
            onSelect={selectRow}
          />
          </div>
          )}
        </div>

        {/* Tree/editor divider — same drag mechanism, horizontal direction. */}
        <div
          role="separator"
          aria-orientation="vertical"
          className="mx-0.5 w-1.5 shrink-0 cursor-col-resize rounded-full hover:bg-accent/40"
          {...split.handleProps}
        />

        <Pane className="mr-2 flex flex-1 flex-col">
          {showChanges ? (
            <ChangesView
              sessionId={sessionId}
              status={git.status}
              onClose={() => setShowChanges(false)}
              onOpenFile={(path) => {
                setShowChanges(false);
                void file.open(path);
              }}
            />
          ) : (
          <>
          {file.error !== undefined && (
            <div className="p-2">
              <ErrorState compact description={file.error} />
              <button
                type="button"
                className="mt-1 cursor-pointer text-xs text-text-tertiary hover:text-text-primary"
                onClick={file.clearError}
              >
                {s.dismiss}
              </button>
            </div>
          )}
          {file.opening !== undefined ? (
            <EditorSkeleton path={file.opening} label={s.openingFile} />
          ) : file.file === undefined ? (
            <p className="m-auto max-w-[30ch] p-4 text-center text-[13px] text-text-secondary">
              {file.unshowable === undefined ? s.noFileOpen : s.cantShow(file.unshowable)}
            </p>
          ) : (
            <>
              <div className="flex items-center gap-1.5 py-1.5 pr-1.5 pl-3">
                <span className="flex-1 truncate text-xs text-text-secondary" title={file.file.path}>
                  {file.file.path}
                </span>
                {file.dirty && <span className="shrink-0 text-xs text-text-tertiary">{s.unsaved}</span>}
                {isMarkdown && (
                  <Button
                    size="sm"
                    variant="ghost"
                    aria-pressed={preview}
                    title={preview ? s.showSource : s.showPreview}
                    onClick={() => setPreview((p) => !p)}
                  >
                    {preview ? s.showSource : s.showPreview}
                  </Button>
                )}
                <Button
                  size="sm"
                  disabled={!canSave}
                  title={busy ? s.busyHint : undefined}
                  onClick={() =>
                    void file.save().then((ok) => {
                      if (ok) void git.refresh();
                    })
                  }
                >
                  {file.saving ? s.saving : s.save}
                </Button>
              </div>
              {busy && !(isMarkdown && preview) && <p role="status" className="px-3 py-1.5 text-xs text-text-secondary">{s.busyHint}</p>}
              <div className="min-h-0 flex-1 overflow-auto">
                {isMarkdown && preview ? (
                  // Preview reads the LIVE draft, not the saved file, so it
                  // reflects edits before they're written.
                  <div className="p-3">
                    <Markdown text={file.draft} />
                  </div>
                ) : (
                <Suspense fallback={<Loader />}>
                  <CodeEditor
                    value={file.draft}
                    language={languageForPath(file.file.path)}
                    readOnly={busy}
                    onChange={file.setDraft}
                    onSelect={setOpenSelection}
                  />
                </Suspense>
                )}
              </div>
            </>
          )}
          </>
          )}
        </Pane>
      </div>

      {/* Below the tree/editor row and above the git toolbar — the same place
          VS Code puts it. Mounted only when open so a closed panel costs
          nothing, and its height is remembered across open/close within the
          session. */}
      {bottom.open && (
        <BottomPanel
          height={bottom.height}
          available={bottom.available}
          onHeightChange={bottom.setHeight}
          onClose={bottom.close}
        >
          {(tab, visible) => {
            if (tab === 'terminal') return <TerminalTab sessionId={sessionId} />;
            if (tab === 'output') return <OutputTab visible={visible} />;
            return <DebugConsole />;
          }}
        </BottomPanel>
      )}

      <GitToolbar
        status={git.status}
        busy={git.busy}
        working={busy}
        error={git.error}
        unread={git.unread}
        onClearError={git.clearError}
        onCommit={git.commit}
        onPush={git.push}
        onShowChanges={() => setShowChanges(true)}
      />
    </aside>
  );
}
