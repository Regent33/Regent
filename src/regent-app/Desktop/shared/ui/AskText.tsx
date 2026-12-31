// The words of a question card. A permission to run a program came as one endless
// `{"code":"…\n…"}` that nobody can judge (owner, 2026-12-31): it is laid out and
// folded like every other permission (ActionText). All else stays a sentence.
import { ActionText } from '@/shared/ui/ActionText';

/** `approval_question` in the engine writes it (session_ctx/cards.rs). */
const PERMISSION = /^(Regent (?:wants to use [^:]+|asks)): ([\s\S]*\{"[\s\S]+)\. Allow it\?$/;

export function AskText({ prompt, className, id }: { prompt: string; className: string; id?: string }) {
  const [, lead, action] = PERMISSION.exec(prompt) ?? [];
  if (action === undefined) return <p id={id} className={className}>{prompt}</p>;
  return <div id={id}><ActionText lead={lead} action={action} /></div>;
}
