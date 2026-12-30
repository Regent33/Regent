// Which microphones the App has open, asked across its windows: a call,
// dictation or a hold. "Hey Regent" listens only while there are none, so it
// never hears Regent's own voice or a conversation already under way.
const CHANNEL = 'regent.mic.open';
const ANSWER_MS = 200;

/** Announces `stream`, and answers for it until its tracks are stopped. */
export function noteOpenMic(stream: MediaStream): void {
  const channel = new BroadcastChannel(CHANNEL);
  channel.onmessage = ({ data }) => {
    if (!stream.getTracks().some((track) => track.readyState === 'live')) channel.close();
    else if (data === 'query') channel.postMessage('open');
  };
  channel.postMessage('open');
}

export interface OpenMics {
  readonly any: () => Promise<boolean>;
  readonly stop: () => void;
}

/** `onOpen` runs as soon as one opens. */
export function watchOpenMics(onOpen: () => void): OpenMics {
  const channel = new BroadcastChannel(CHANNEL);
  let answered = false;
  channel.onmessage = ({ data }) => {
    if (data !== 'open') return;
    answered = true;
    onOpen();
  };
  return {
    any: async () => {
      answered = false;
      channel.postMessage('query');
      await new Promise((resolve) => setTimeout(resolve, ANSWER_MS));
      return answered;
    },
    stop: () => channel.close(),
  };
}
