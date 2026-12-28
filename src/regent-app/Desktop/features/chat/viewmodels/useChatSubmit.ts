'use client';
import { useCallback, useRef, type Dispatch, type RefObject } from 'react';
import { deaconRequest } from '@/shared/infrastructure/rpc/client';
import { settleLocalPreviews } from '@/shared/state/localPreviews';
import { currentOpenFile } from '@/shared/state/openFile';
import { editorChipLabel } from '@/shared/kernel/promptDecorations';
import type { ChatEvent } from '@/shared/kernel/transcript';
import { echoAfterPreviews } from '@/features/chat/data/echoAfterPreviews';
import { isLocalCommand, parseSlashCommand, runLocalCommand } from '@/features/chat/data/localCommands';
import { stageAttachments } from '@/features/chat/data/eventDetails';
import { createStagingEnd } from '@/features/chat/data/stagingEnd';
import type { ChatSession } from './useChatSession';

const RPC_TURN_ERROR = -32000;

export function useChatSubmit(ensureSession: ChatSession['ensureSession'], dispatch: Dispatch<ChatEvent>, aliveRef: RefObject<boolean>) {
  // Every echo waits for the one before it, so they land in submit order.
  const echoes = useRef<Promise<void>>(Promise.resolve());
  const submit = useCallback(
    (text: string, attachments?: readonly File[], onDisk: readonly string[] = []) => {
      const files = attachments ?? [];
      const names = [...files.map((file) => file.name), ...onDisk];
      // CLI-parity slash commands (`/status`, `/model`, …) execute as direct
      // RPCs and render locally — they never enter the model pipeline.
      const cmd = parseSlashCommand(text);
      if (cmd !== undefined && isLocalCommand(cmd.name)) {
        settleLocalPreviews(names); // they never travel: let the Files go
        echoes.current = echoAfterPreviews(echoes.current, [], () => dispatch({ type: 'submitted', text }));
        void echoes.current.then(() => runLocalCommand(cmd)).then((reply) => {
          if (!aliveRef.current) return;
          dispatch({ type: 'reply', text: reply });
          dispatch({ type: 'ended' });
        });
        return;
      }
      // Echo the user's message (and the pending dots via busy) right away —
      // session.create builds the whole agent and can take seconds; the
      // submit must never feel dead while that runs. The one wait is for its
      // pictures' local previews, and that is time-boxed (echoAfterPreviews).
      // Attachment names and the editor context ride along as chips, so the
      // message shows what it carried before staging has uploaded anything —
      // and matches what a reload rebuilds from the stored prompt.
      const opened = currentOpenFile();
      const chipContext = opened.enabled ? editorChipLabel(opened) : undefined;
      const echoed = echoAfterPreviews(echoes.current, files, () => {
        if (!aliveRef.current) return;
        dispatch({
          type: 'submitted',
          text,
          ...(names.length > 0 ? { attachments: names } : {}),
          ...(chipContext === undefined ? {} : { context: chipContext }),
        });
      });
      echoes.current = echoed;
      void (async () => {
        // However this ends, the Files stop being pinned as in flight, and this
        // message's pictures stop pulsing (the reducer never guesses whose).
        let stagedInto: string | undefined;
        const endStaging = createStagingEnd(names, dispatch);
        try {
          const [created] = await Promise.all([ensureSession(), echoed]);
          if (!aliveRef.current) return;
          if (!created.ok) {
            endStaging();
            dispatch({ type: 'failed', message: created.error, unsent: text });
            return;
          }
          const sessionId = created.id;
          const staged = await stageAttachments(sessionId, files, () => aliveRef.current, onDisk);
          if (staged === null) return;
          if ('error' in staged) {
            // Not on disk: the chips leave their pending state honestly.
            endStaging();
            dispatch({ type: 'failed', message: staged.error, unsent: text });
            return;
          }
          // On disk now: settle FIRST (so the staged path in this session
          // finds the preview), then swap the chips' names for those paths.
          stagedInto = sessionId;
          settleLocalPreviews(names, sessionId);
          endStaging(staged.paths);
          // What the coding panel has open travels with the turn, so the agent
          // works on the file the user is actually looking at instead of asking
          // which one they meant. Read at SUBMIT time, not render time — the
          // user may open a different file while typing.
          // The chip above the composer is the switch: off means nothing from
          // the panel travels, however much is open.
          const editor = currentOpenFile();
          const share = editor.enabled;
          const result = await deaconRequest('prompt.submit', {
            session_id: sessionId,
            text,
            ...(staged.paths.length > 0 ? { attachments: staged.paths } : {}),
            ...(share && editor.path !== undefined ? { open_file: editor.path } : {}),
            ...(share && editor.path === undefined && editor.folder !== undefined
              ? { open_folder: editor.folder }
              : {}),
            ...(share && editor.selection !== undefined
              ? {
                  selection: {
                    start_line: editor.selection.startLine,
                    end_line: editor.selection.endLine,
                    text: editor.selection.text,
                  },
                }
              : {}),
          });
          if (!aliveRef.current || result.ok) return;
          const code = (result.error.cause as { code?: number } | undefined)?.code;
          // rpc turn failures arrived as turn.complete {error}; report the rest
          // (bridge dead, boundary rejection) since no event will follow.
          if (result.error.kind !== 'rpc' || code !== RPC_TURN_ERROR) {
            // Refused at the door; with the bridge gone it may have got through.
            const unsent = result.error.kind === 'rpc' ? { unsent: text } : {};
            dispatch({ type: 'failed', message: result.error.message, ...unsent });
          }
        } finally {
          // Safety net for any path that left without saying (a throw).
          if (aliveRef.current) endStaging();
          settleLocalPreviews(names, stagedInto);
        }
      })();
    },
    [ensureSession, dispatch, aliveRef],
  );

  return submit;
}
