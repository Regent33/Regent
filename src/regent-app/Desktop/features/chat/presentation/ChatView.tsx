'use client';
// One chat surface: empty state = the home hero over the composer; once the
// first message lands it becomes the streaming transcript. Remounted (via
// `key`) when the session id changes, so state never leaks across sessions.
import { useEffect, useMemo, useState } from 'react';
import { useRouter } from '@/shared/infrastructure/router/adapter';
import { handleChatControl } from '../data/chatControl';
import { t } from '@/shared/i18n/t';
import { setActiveSession } from '@/shared/state/activeSession';
import { showFiles, useFilesOpen } from '@/shared/state/filesPanel';
import { useBeside } from '@/shared/state/pathLinks';
import { Wave } from '@/shared/ui/dots/Wave';
import { deaconRequest } from '@/shared/infrastructure/rpc/client';
import { useTurnActivity } from '@/shared/state/deaconBus';
import { ScrollToBottomButton } from '@/shared/ui/ScrollToBottomButton';
import { ChatFind } from '@/features/chat/presentation/ChatFind';
import { KeepThis } from '@/features/chat/presentation/KeepThis';
import { SideAnswers } from '@/features/chat/presentation/SideAnswers';
import { Composer } from '@/features/chat/presentation/Composer';
import { chatBusy } from '@/features/chat/presentation/chatDisplayState';
import { busySubmitAction } from '@/features/chat/domain/promptQueue';
import { Transcript } from '@/shared/ui/Transcript';
import { TurnToolsContext } from '@/shared/ui/turnTools';
import { isLocalCommand, parseSlashCommand, runLocalCommand } from '@/features/chat/data/localCommands';
import { useSideQuestions } from '@/features/chat/viewmodels/useSideQuestions';
import { useChatPaper } from '@/features/chat/viewmodels/useChatPaper';
import { useChatSession } from '@/features/chat/viewmodels/useChatSession';
import { useAutoScroll } from '@/features/chat/viewmodels/useAutoScroll';
import { useTurnBack } from '@/features/chat/viewmodels/useTurnBack';
import { useWaiting } from '@/features/chat/viewmodels/useWaiting';
import { useWhileBusy } from '@/shared/state/whileBusy';
import { RunInChat } from '@/features/chat/presentation/RunInChat';
import { WorkspacePanel } from '@/features/workspace/presentation/WorkspacePanel';
import { openFolderMessage } from '@/features/workspace/domain/workspaceModel';
import { usePublishLinkBase } from '@/features/chat/viewmodels/usePublishLinkBase';
import { JobCards } from '@/features/jobs/presentation/JobCards';
import { Hero } from '@/features/chat/presentation/Hero';

export function ChatView({ sessionId, draft }: { sessionId?: string; draft?: string }) {
  const {
    state,
    resuming,
    sessionId: liveSessionId,
    dispatch,
    submit,
    stop,
    respondApproval,
    respondQuestion,
    ensureSession,
  } = useChatSession(sessionId);
  const panelOpen = useFilesOpen();
  // Alt+click on a file in the chat opens it beside the chat.
  const beside = useBeside();
  useEffect(() => {
    if (beside !== undefined) showFiles(true);
  }, [beside]);
  // Maximized hides the chat column outright — "full screen" that leaves a
  // squeezed ribbon of chat behind isn't full screen.
  const [panelMaximized, setPanelMaximized] = useState(false);
  // Bumped on a workspace rebind. The panel keys off it so root, tree and
  // git status all refetch — the session id is unchanged, so nothing else
  // would tell them the tree moved.
  const [workspaceEpoch, setWorkspaceEpoch] = useState(0);

  // Opening a folder attaches it to THIS conversation.
  //
  // It used to start a new chat and navigate there whenever the session already
  // existed, because the workspace was fixed at birth and there was nowhere to
  // put a folder picked mid-conversation. Reported 2026-07-29: you pick a repo
  // and the conversation you were in disappears. `workspace.set` rebinds the
  // live session instead — the deacon recomputes the sandbox jail exactly as it
  // would at birth, so opening a real repo still jails the session to it.
  // Returns a message to show on failure, undefined on success. A rebind can
  // fail for reasons the user must see — a deacon too old to have the method
  // (the pinned REGENT_DEACON_PATH install did exactly this), a path that is
  // not a directory — and the first cut of this discarded the Result, which
  // made a real error look like a button that does nothing.
  const openWorkspace = async (path: string) => {
    if (liveSessionId === undefined) {
      await ensureSession(path);
      return undefined;
    }
    const bound = await deaconRequest('workspace.set', {
      session_id: liveSessionId,
      root: path,
    });
    if (bound.ok) setWorkspaceEpoch((n) => n + 1);
    return openFolderMessage(bound.ok, bound.ok ? undefined : bound.error.message);
  };
  usePublishLinkBase(liveSessionId, workspaceEpoch);
  const activity = useTurnActivity(liveSessionId);
  const busy = chatBusy(state.busy, activity);
  const items = state.items;
  const turnTools = useTurnBack({ sessionId: liveSessionId, items, busy, submit, dispatch });
  const fresh = items.length === 0 && !resuming;
  const { column, dock, peeks, sent } = useChatPaper(fresh, busy);
  const { ref: scrollRef, atBottom, scrollToBottom, following, hold } = useAutoScroll<HTMLDivElement>();

  // Every file path this conversation's tools touched — already on the tool
  // rows (live and resumed alike), so the panel can scope the shared sandbox
  // to this session's own folders without any extra backend state.
  const touchedPaths = useMemo(
    () =>
      items.flatMap((item) =>
        item.kind === 'tool' && item.detail !== undefined ? [item.detail] : [],
      ),
    [items],
  );

  // Sent while he works, a message interrupts him or waits, as chosen.
  const whileBusy = useWhileBusy();
  const waiting = useWaiting({ busy, end: state.end, chat: liveSessionId ?? sessionId, send: submit });
  const router = useRouter();
  const side = useSideQuestions(ensureSession);
  const last = items[items.length - 1];
  const onSubmit = (text: string, attachments?: readonly File[], otherWay?: boolean) => {
    if (handleChatControl(text, attachments ?? [], {
      busy, pending: busy && last?.kind === 'approval' && last.resolved === undefined && last.tool !== 'ask_user',
      fresh: () => router.push('/'), stop, respond: respondApproval, note: side.note,
    })) return;
    if (side.handle(text, attachments, { sessionId: liveSessionId, busy, send: submit })) return;
    // Looking something up needs no model, so the answer that runs goes on.
    const command = busy ? parseSlashCommand(text) : undefined;
    if (command !== undefined && isLocalCommand(command.name)) {
      void runLocalCommand(command).then(side.note);
      return;
    }
    sent();
    scrollToBottom(); // to what they just said, wherever they were reading
    switch (busySubmitAction(busy, otherWay === true, whileBusy)) {
      // Stop the turn in flight and take this one instead. The stop is
      // fire-and-forget — `busy` flips on the turn.interrupted event, and
      // queueing here would make this message wait for the turn it cancelled.
      case 'barge':
        stop(true);
        submit(text, attachments);
        return;
      case 'queue':
        waiting.add(text, attachments);
        return;
      default:
        submit(text, attachments);
    }
  };
  // Publish the shown session to the titlebar's session menu.
  useEffect(() => {
    setActiveSession(liveSessionId);
    return () => setActiveSession(undefined);
  }, [liveSessionId]);

  return (
    <div className="flex h-full">
      <div
        ref={column}
        className={`relative h-full min-w-0 flex-1 flex-col ${panelOpen && panelMaximized ? 'hidden' : 'flex'} ${
          fresh ? `justify-center ${peeks ? 'pb-[max(3vh,min(27vh,250px))]' : 'pb-[3vh]'}` : ''
        }`}
      >
      {items.length > 0 && <ChatFind view={scrollRef} hold={hold} sessionId={liveSessionId} />}
      {/* The composer floats OVER the transcript (absolute, below) so chat
          content extends and scrolls behind it. Composer clearance is the
          Transcript's own bottom sentinel (bottomClearance below) — padding
          on THIS scroll container doesn't work: Chromium excludes a scroll
          container's bottom padding from the scrollable extent of overflowing
          content, so a full scroll still buried the last message under the
          composer. */}
      <div ref={scrollRef} className={fresh ? 'shrink-0' : 'soft-ends relative [--dock:inherit] [--soft-under:calc(var(--dock,58px)+8px)] min-h-0 flex-1 overflow-y-auto'}>
        {resuming && items.length === 0 ? (
          <div className="flex h-full items-center justify-center">
            <Wave />
          </div>
        ) : items.length === 0 ? (
          <Hero />
        ) : (
          <RunInChat sessionId={liveSessionId} ready={!busy}>
            <TurnToolsContext value={turnTools}>
              <Transcript
                items={items}
                busy={busy}
                onApproval={respondApproval}
                onQuestion={respondQuestion}
                stickToBottom={following}
                bottomClearance="[--dock:inherit] h-[calc(var(--dock,58px)+78px)]"
              />
            </TurnToolsContext>
          </RunInChat>
        )}
      </div>
      {/* Sibling of the scroll container (NOT inside it) — an abspos child of a
          scrolling element scrolls away with the content; here it stays pinned
          just above the floating composer. */}
      {!atBottom && items.length > 0 && (
        <ScrollToBottomButton onClick={scrollToBottom} className="[--dock:inherit] bottom-[calc(var(--dock,58px)+78px)]" />
      )}
      <div ref={dock} className={fresh ? 'mt-[clamp(52px,8.4vh,84px)]' : 'absolute inset-x-0 bottom-8'}>
        <SideAnswers side={side} />
        <KeepThis sessionId={liveSessionId} />
        <JobCards sessionId={liveSessionId} />
        <Composer
          busy={busy}
          sessionId={liveSessionId ?? sessionId}
          onSubmit={onSubmit}
          onStop={stop}
          waiting={waiting}
          fresh={fresh}
          initialValue={draft}
        />
      </div>
      </div>
      {panelOpen && (
        <WorkspacePanel
          key={workspaceEpoch}
          sessionId={liveSessionId}
          busy={busy}
          touchedPaths={touchedPaths}
          onOpenFolder={openWorkspace}
          onBegin={ensureSession}
          maximized={panelMaximized}
          onToggleMaximize={() => setPanelMaximized((m) => !m)}
          onClose={() => {
            showFiles(false);
            setPanelMaximized(false);
          }}
        />
      )}
    </div>
  );
}
