import { t } from '@/shared/i18n/t';
import { parseSlashCommand } from './localCommands';
import { call } from './commandRpc';

export function sideQuestion(text: string): string | undefined {
  const parsed = parseSlashCommand(text);
  return parsed?.name === 'btw' ? parsed.args : undefined;
}

type Open = () => Promise<{ ok: true; id: string } | { ok: false; error: string }>;

export async function answerAside(question: string, open: Open, rpc = call): Promise<string> {
  const s = t().chat.aside;
  if (!question) return s.usage;
  if ([...question].length > 2000) return s.tooLong;
  try {
    const session = await open();
    if (!session.ok) return session.error;
    const result = await rpc('session.aside', { session_id: session.id, text: question });
    const answer = (result as { answer?: unknown } | null)?.answer;
    return typeof answer === 'string' && answer.trim() ? answer.trim() : s.none;
  } catch (error) {
    return error instanceof Error ? error.message : String(error);
  }
}
