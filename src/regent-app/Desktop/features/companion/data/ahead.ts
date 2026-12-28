// "Open Notepad and type hello" has Notepad open before the sentence ends.
// While the keys are held, what was said so far goes to the voice server on
// this computer; the engine decides whether it already asks for something, and
// whether hearing more can help. Most questions are let go after one look.
import { postSpeech } from '@/features/butler/data/earlySpeech';
import { liveModel } from '@/features/butler/data/speechClient';

/** Seconds of speech before the first try, and between two. */
const FIRST = 1.2;
const NEXT = 0.4;
/** The level that counts as speech (see `earlySpeech`). */
const VOICED = 0.004;

type Send = (frames: Float32Array[], rate: number) => Promise<{ again: boolean }>;

/** One for each recording: call it with every new frame. */
export function workAhead(send: Send = post) {
  let voiced = 0;
  let due = FIRST;
  let waiting = false;
  return (frames: Float32Array[], rate: number, rms: number) => {
    if (rms <= VOICED) return;
    voiced += (frames.at(-1)?.length ?? 0) / rate;
    if (waiting || voiced < due) return;
    waiting = true;
    due = voiced + NEXT;
    // Stays "waiting", and so asks no more, once there is nothing to gain.
    void send(frames.slice(), rate)
      .then(({ again }) => { waiting = !again; })
      .catch(() => undefined);
  };
}

const post: Send = async (frames, rate) => {
  const reply = await postSpeech('/call/ahead', frames, rate, 8000);
  // No session yet: the engine is still opening.
  if (!reply) return { again: !liveModel() };
  return { again: reply.ok && (await reply.json())?.again === true };
};
