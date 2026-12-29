// One transcript row — user bubbles are a quiet right-aligned block,
// assistant replies flat (flat-not-boxed), thinking/tool rows quiet activity
// lines (Hermes-style per-turn structure), approvals an actionable card,
// errors verbatim. A row is drawn again only when its own item changed.
import { memo, useContext } from 'react';
import { Button } from '@/shared/ui/Button';
import { ErrorState } from '@/shared/ui/ErrorState';
import { Wave } from '@/shared/ui/dots/Wave';
import { QuestionCard } from '@/shared/ui/question/QuestionCard';
import { Markdown } from '@/shared/ui/Markdown';
import { ThinkingRow } from '@/shared/ui/ThinkingRow';
import { SpecDiagram, Writing } from '@/shared/ui/markdown/SpecDiagram';
import { t } from '@/shared/i18n/t';
import type { QuestionnaireAnswer } from '@/shared/kernel/questionnaire';
import type { TranscriptItem } from '@/shared/kernel/transcript';
import { growingReply } from '@/shared/diagram/growing';
import { bareSpec } from '@/shared/diagram/presentSpec';
import { closeSpecFence } from '@/shared/diagram/specFence';
import { ToolRow } from '@/shared/ui/ToolRow';
import { MadeView } from '@/shared/ui/madeView';
import { toolName } from '@/shared/ui/toolName';
import { errorWords } from '@/shared/ui/turnError';
import { UserMessage } from '@/shared/ui/UserMessage';

export interface MessageRowProps {
  item: TranscriptItem;
  /** Its place in the transcript. */
  at: number;
  /** `feedback` is the free-text answer to an `ask_user` question; the deacon
   * has always accepted it on `approval.respond` and the app never sent it. */
  onApproval?: (approved: boolean, feedback?: string, card?: string) => void;
  onQuestion?: (answer: QuestionnaireAnswer) => void;
}

function Answer({ item }: { item: Extract<TranscriptItem, { kind: 'assistant' }> }) {
  const Made = useContext(MadeView);
  // A diagram in a block is drawn where it stands (Markdown). Some models
  // write it without one, at the start or the end: that one is drawn first.
  const reply = closeSpecFence(item.text);
  const bare = bareSpec(reply);
  // While it is still being written, what is there of it is drawn already.
  const { spec, text } = (item.streaming && bare.spec === null && reply.trimStart().startsWith('{') ? growingReply(reply) : undefined) ?? bare;
  return (
    <div>
      {spec !== null && <SpecDiagram spec={spec} />}
      {text !== '' && (
        <Writing value={item.streaming === true}>
          <Markdown text={text} />
        </Writing>
      )}
      {item.made !== undefined && Made !== undefined && <Made files={item.made} text={item.text} />}
      {item.streaming && <Wave className="mt-3" />}
    </div>
  );
}

export const MessageRow = memo(function MessageRow({ item, at, onApproval, onQuestion }: MessageRowProps) {
  const s = t().chat.transcript;

  if (item.kind === 'user') return <UserMessage item={item} at={at} />;

  if (item.kind === 'assistant') return <Answer item={item} />;

  if (item.kind === 'thinking') return <ThinkingRow text={item.text} ms={item.ms} live={item.live} />;

  if (item.kind === 'tool') return <ToolRow item={item} />;

  if (item.kind === 'notice') {
    return (
      <p
        className={`text-xs ${item.tone === 'warn' ? 'text-danger' : 'text-text-tertiary'}`}
        role="status"
      >
        {item.text}
      </p>
    );
  }

  if (item.kind === 'approval') {
    return (
      <div role={item.resolved === undefined ? 'alert' : undefined} className="rounded-xl bg-surface-raised px-4 py-3.5 shadow-[inset_0_0_0_1px_var(--stroke-secondary)]">
        <p className="text-[13.5px] font-semibold text-text-primary">{s.approvalTitle}</p>
        <p className="mt-0.5 text-[13px] text-text-secondary">
          {toolName(item.tool)} · {item.action}
        </p>
        {item.reason !== '' && <p className="mt-0.5 text-xs text-text-tertiary">{item.reason}</p>}
        {item.resolved === undefined ? (
          <div className="mt-2 flex gap-2">
            <Button size="sm" onClick={() => onApproval?.(true, undefined, item.card)}>
              {s.approve}
            </Button>
            <Button variant="secondary" size="sm" onClick={() => onApproval?.(false, undefined, item.card)}>
              {s.deny}
            </Button>
          </div>
        ) : (
          <p className="mt-1.5 text-xs text-text-tertiary">
            {s[item.resolved]}
          </p>
        )}
      </div>
    );
  }

  if (item.kind === 'question') {
    return (
      <QuestionCard
        questionnaire={item.questionnaire}
        answered={item.answered}
        onRespond={onQuestion}
      />
    );
  }

  return <ErrorState compact description={errorWords(item)} />;
});
