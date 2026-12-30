// What Regent is saying right now, kept as it goes to the screen: it tells his own
// voice from the speakers (isSelfEcho). Split from callLoop (file-size rule).
import type { CallSinks } from '@/features/butler/data/callTypes';
import type { LoopState } from '@/features/butler/data/loopState';

export function trackSaying(s: LoopState, sinks: CallSinks) {
  // A filler stays when the reply arrives: the mic hears it a moment later.
  const saying = { reply: '', filler: '' };
  const tracked: CallSinks = {
    ...sinks,
    setQuestion: (q) => {
      if (q) s.waitingForAnswer = false;
      s.asking = q !== null;
      sinks.setQuestion(q);
    },
    setReply: (reply) => {
      if (reply.trim()) s.waitingForAnswer = false;
      saying.reply = reply;
      sinks.setReply(reply);
    },
    // A live model's words come here instead, whole each time.
    liveCaption: (heard, reply, complete) => {
      if (reply.trim()) s.waitingForAnswer = false;
      saying.reply = reply;
      sinks.liveCaption?.(heard, reply, complete);
    },
    setFiller: (filler) => {
      saying.filler = filler;
      sinks.setFiller(filler);
    },
  };
  return { saying, tracked };
}
