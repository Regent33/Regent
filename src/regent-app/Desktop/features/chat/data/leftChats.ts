// A chat goes on while another page is open. What happens in it meanwhile is
// kept here, so that coming back shows all of the running answer, the question
// that waits, and why an answer didn't come: the engine's history has none of
// these yet, or never.
import { subscribe } from '@/shared/state/deaconBus';
import { type ChatEvent, type TranscriptState, reduceTranscript } from '@/shared/kernel/transcript';
import { chatEvents } from './chatEvents';
import { type CodeWork, followCode } from './codeFlow';

const left = new Map<string, { state: TranscriptState; stop: () => CodeWork }>();

/** All that was said stands in the history, unless it runs or it failed. */
const onlyHere = (state: TranscriptState): boolean => state.busy || state.items.at(-1)?.kind === 'error';

/** `work`: the coding session it follows. */
export function leaveChat(id: string, state: TranscriptState, work?: CodeWork, listen: typeof subscribe = subscribe): void {
  if (!onlyHere(state)) return;
  const chat = { state, stop: (): CodeWork => ({ active: false, sessions: [] }) };
  const dispatch = (event: ChatEvent) => {
    chat.state = reduceTranscript(chat.state, event);
    if (!onlyHere(chat.state)) backToChat(id);
  };
  const code = followCode(dispatch, work, listen);
  const stop = listen(
    { sessionId: id },
    chatEvents({
      dispatch,
      aliveRef: { current: true },
      code,
      bargeRef: { current: false },
      bargeCountRef: { current: 0 },
    }),
  );
  chat.stop = () => {
    stop();
    return code.leave();
  };
  left.set(id, chat);
}

/** What the chat looks like now, for the page that takes it over again. */
export function backToChat(id: string): { state: TranscriptState; work: CodeWork } | undefined {
  const chat = left.get(id);
  left.delete(id);
  return chat && { work: chat.stop(), state: chat.state };
}
