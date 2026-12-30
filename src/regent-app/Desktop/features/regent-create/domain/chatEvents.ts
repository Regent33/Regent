// The deacon events a creation's conversation shows, as transcript events.
// A small subset of what the chat page handles: text, tool rows, approvals,
// questions and the end of a turn. Anything else is not drawn here.
import { t } from '@/shared/i18n/t';
import type { Questionnaire } from '@/shared/kernel/questionnaire';
import type { ChatEvent, TranscriptItem } from '@/shared/kernel/transcript';

interface EventLike {
  readonly method: string;
  readonly params: Record<string, unknown>;
}

const str = (v: unknown): string | undefined => (typeof v === 'string' ? v : undefined);

export function toChatEvents({ method, params: p }: EventLike): ChatEvent[] {
  switch (method) {
    case 'message.delta':
      return str(p.text) === undefined ? [] : [{ type: 'delta', text: p.text as string }];
    case 'message.complete':
      return str(p.reply) === undefined ? [] : [{ type: 'reply', text: p.reply as string }];
    case 'tool.start':
      return str(p.tool) === undefined ? [] : [{ type: 'tool-start', name: p.tool as string }];
    case 'tool.complete':
      return str(p.tool) === undefined ? [] : [{ type: 'tool-end', name: p.tool as string, isError: p.is_error === true }];
    case 'approval.request':
      return [{ type: 'approval', tool: str(p.tool) ?? '?', action: str(p.action) ?? '', reason: str(p.reason) ?? '', ...(str(p.card) === undefined ? {} : { card: str(p.card) }) }];
    case 'question.request':
      return typeof p.questionnaire === 'object' && p.questionnaire !== null
        ? [{ type: 'question', questionnaire: p.questionnaire as Questionnaire }]
        : [];
    case 'turn.complete':
    case 'turn.interrupted':
      return [{ type: 'ended', error: str(p.error) }];
    case 'deacon.exited':
      return [{ type: 'failed', message: t().chat.transcript.backendGone }];
    default:
      return [];
  }
}

export interface ToolWords {
  readonly saving: string;
  readonly saved: string;
  readonly failed: string;
  /** Any other step while it runs. */
  readonly working: string;
}

/** The thread as a person reads it: the project tool in words, not
 * `create_project`; another step only while it runs (it is progress); a
 * finished step left out, since the reply under it says what happened. */
export function shownItems(items: readonly TranscriptItem[], words: ToolWords): TranscriptItem[] {
  return items.flatMap((item): TranscriptItem[] => {
    if (item.kind !== 'tool') return [item];
    if (item.name === 'create_project') {
      const name = !item.done ? words.saving : item.isError === true ? words.failed : words.saved;
      return [{ ...item, name }];
    }
    return item.done ? [] : [{ ...item, name: words.working }];
  });
}
