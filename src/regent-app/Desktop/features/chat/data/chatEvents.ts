import type { Dispatch, RefObject } from 'react';
import { t } from '@/shared/i18n/t';
import { isInner } from '@/shared/ui/toolName';
import { type DeaconEvent } from '@/shared/state/deaconBus';
import type { ChatEvent } from '@/shared/kernel/transcript';
import { bargeNotice } from '@/features/chat/domain/promptQueue';
import { goalNote } from '@/features/chat/data/workCommands';
import type { CodeFlow } from '@/features/chat/data/codeFlow';
import { askedFrom, codeFromArgs, detailFromResult, detailFromStart, madeFiles } from '@/features/chat/data/eventDetails';

interface EventContext {
  dispatch: Dispatch<ChatEvent>;
  aliveRef: RefObject<boolean>;
  /** Its coding session, if it has one at work. */
  code: Pick<CodeFlow, 'begin' | 'end'>;
  bargeRef: RefObject<boolean>;
  bargeCountRef: RefObject<number>;
}

/** What an event of the engine does to a transcript. */
export function chatEvents({ dispatch, aliveRef, code, bargeRef, bargeCountRef }: EventContext) {
  return (event: DeaconEvent) => {
    if (!aliveRef.current) return;
    const p = event.params;
    switch (event.method) {
      case 'model.credit':
        if (typeof p.text === 'string') dispatch({ type: 'notice', text: p.text, tone: 'warn' });
        break;
      case 'message.delta':
        if (typeof p.text === 'string') dispatch({ type: 'delta', text: p.text });
        break;
      case 'thinking.delta':
        if (typeof p.text === 'string') {
          dispatch({ type: 'thinking', text: p.text, ms: typeof p.ms === 'number' ? p.ms : undefined });
        }
        break;
      case 'message.complete':
        if (typeof p.reply === 'string') dispatch({ type: 'reply', text: p.reply });
        break;
      case 'goal.progress': {
        const note = goalNote(p);
        if (note !== undefined) dispatch({ type: 'notice', ...note, round: true });
        break;
      }
      case 'tool.start':
        if (typeof p.tool === 'string' && !isInner(p.tool)) {
          if (p.tool === 'code_task') code.begin();
          dispatch({
            type: 'tool-start',
            name: p.tool,
            detail: detailFromStart(p),
            code: codeFromArgs(p.args_detail),
          });
        }
        break;
      case 'tool.complete':
        if (typeof p.tool === 'string') {
          if (p.tool === 'code_task') code.end();
          dispatch({
            type: 'tool-end',
            name: p.tool,
            isError: p.is_error === true,
            ...detailFromResult(p.result_summary),
          });
        }
        break;
      case 'approval.request':
      case 'question.request': {
        const asked = askedFrom(event);
        if (asked !== undefined) dispatch(asked);
        break;
      }
      case 'turn.complete':
        // A stop that lost the race (the turn finished first) leaves the
        // barge flag armed — it must not colour a later, deliberate Stop.
        bargeRef.current = false;
        dispatch({
          type: 'ended',
          error: typeof p.error === 'string' ? p.error : undefined,
          why: typeof p.why === 'string' ? p.why : undefined,
          about: typeof p.about === 'string' ? p.about : undefined,
          made: madeFiles(p.made),
        });
        break;
      // Two different gestures arrive on one event. A BARGE-IN (typing over
      // the answer) is followed by a new message, so it ends with a quiet
      // acknowledgement rather than the backend's "core: interrupted" in red.
      // Plain Stop did what it was pressed for: that is no error either.
      case 'turn.interrupted':
        if (bargeRef.current) {
          bargeRef.current = false;
          bargeCountRef.current += 1;
          dispatch({
            type: 'ended',
            barge: true,
            notice: bargeNotice(t().chat.composer.interrupted, bargeCountRef.current - 1),
          });
        } else {
          dispatch({ type: 'ended', notice: t().chat.composer.stopped });
        }
        break;
      case 'deacon.exited':
        dispatch({ type: 'failed', message: t().chat.transcript.backendGone });
        break;
      default:
        break;
    }
  };
}
