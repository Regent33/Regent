'use client';
// The buttons where a turn ends: copy the answer and, under the newest one,
// ask again. After an error too: that is when it is needed most.
import { memo, useContext } from 'react';
import { t } from '@/shared/i18n/t';
import type { TranscriptItem } from '@/shared/kernel/transcript';
import { RefreshIcon } from '@/shared/ui/icons';
import { CopyTurn, TurnButton, TurnRow } from '@/shared/ui/TurnRow';
import { waysOut } from '@/shared/ui/turnError';
import { TurnToolsContext } from '@/shared/ui/turnTools';

export interface Turn {
  /** The user's words that began it; none when Regent spoke first. */
  readonly asked?: string;
  /** Its last answer. */
  readonly answer?: string;
  /** Why it ended without one, by the engine's name for it. */
  readonly failed?: string;
}

/** The turns that are over, by the place of the last thing in each. */
export function turnEnds(items: readonly TranscriptItem[], busy: boolean): ReadonlyMap<number, Turn> {
  const ends = new Map<number, Turn>();
  let turn: { asked?: string; answer?: string; failed?: string } = {};
  items.forEach((item, i) => {
    if (item.kind === 'user') turn = { asked: item.text };
    else if (item.kind === 'assistant') turn.answer = item.text;
    else if (item.kind === 'error' && item.why !== undefined) turn.failed = item.why;
    const next = items[i + 1];
    if (item.kind !== 'user' && (next === undefined ? !busy : next.kind === 'user')) ends.set(i, turn);
  });
  return ends;
}

export const TurnEnd = memo(function TurnEnd({ at, asked, answer, failed, newest, steps }: Turn & {
  at: number;
  newest: boolean;
  /** It ended with a step: the row stands under the card of steps. */
  steps: boolean;
}) {
  const tools = useContext(TurnToolsContext);
  const again = newest && tools?.ready === true && asked !== undefined && tools.mine(asked) ? tools.again : undefined;
  const ways = newest && failed !== undefined ? waysOut(failed) : [];
  if (answer === undefined && again === undefined && ways.length === 0) return null;
  const word = answer === undefined;
  const start = steps ? 'steps' : word ? 'word' : 'sign';
  return (
    <TurnRow quiet={!newest} start={start}>
      {answer !== undefined && <CopyTurn text={answer} />}
      {again !== undefined && (
        // With its word when it stands alone: nothing came, so this is the way on.
        <TurnButton label={t().chat.turn.again} said={word} onClick={() => again(at)}>
          <RefreshIcon />
        </TurnButton>
      )}
      {ways.map(({ label, go }) => (
        <TurnButton key={label} label={label} said onClick={go} />
      ))}
    </TurnRow>
  );
});
