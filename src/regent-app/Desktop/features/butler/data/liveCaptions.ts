import type { CallSinks } from './callTypes';

// A fragment may be a partial command. Keep it out of the agent's exit, diagram
// and link handlers: what a live model wants on the page comes on lines of its
// own (`setDrawn`, `setMedia`, `setQuestion`). Archive at most one pair per turn.
export function liveCaptions(sinks: CallSinks): CallSinks {
  let heard = '';
  let reply = '';
  let finished = false;
  let asked = false;
  const show = (complete = false) => {
    if (!finished) sinks.liveCaption?.(heard, reply, complete);
    finished ||= complete;
  };
  /** What was asked, once: as the model starts to answer it, with words or a diagram. */
  const answering = () => {
    if (asked || heard.trim() === '') return;
    asked = true;
    sinks.liveAsked?.(heard);
  };
  show();
  return {
    ...sinks,
    setDrawn: drawn => { answering(); sinks.setDrawn?.(drawn); },
    setHeard: text => { heard = text; show(); },
    setReply: text => {
      answering();
      reply = text;
      show();
    },
    setSpoken: undefined,
    setPhase: phase => {
      if (phase === 'listening') show(true);
      sinks.setPhase(phase);
    },
    finalizeVisual: async () => {},
    waitForVisual: async () => {},
  };
}
