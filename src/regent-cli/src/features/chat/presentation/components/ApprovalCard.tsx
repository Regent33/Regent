import { COPY } from "@app/config/brand.ts";
import { affirmative } from "@features/chat/domain/questionnaire.ts";
import { Panel } from "@shared/ui/components/Panel.tsx";
import { palette, plain } from "@shared/ui/tokens/theme.ts";
import { toolWords } from "@shared/utils/toolWords.ts";
// What Regent may not do without you, in a frame of its own. Enter alone means No.
// Words that aren't a plain yes are a No that says why.
import { Box, Text, useInput } from "ink";
import { useState } from "react";
import { actionLines } from "../../../../../../shared/contracts/actionLines.ts";

const MOST_LINES = 8;
const MOST_LETTERS = 600;
const [YES, NO, WHY] = [0, 1, 2];

/** A yes covers only what can be seen. What is too long for the card stands whole
 * in the chat above it. */
export const fitsInCard = (lines: readonly string[]): boolean =>
  lines.length <= MOST_LINES && lines.join("").length <= MOST_LETTERS;

interface ApprovalCardProps {
  readonly tool: string;
  readonly action: string;
  readonly why?: string | undefined;
  readonly isActive: boolean;
  /** `words`: what was typed instead of picking one. */
  readonly onAnswer: (yes: boolean, words: string) => void;
  readonly onStop: () => void;
}

export function ApprovalCard({ tool, action, why, isActive, onAnswer, onStop }: ApprovalCardProps) {
  const [{ at, typed }, setState] = useState({ at: NO, typed: "" });
  const lines = actionLines(action);
  const fits = fitsInCard(lines);
  // What he does with himself says so in its first line.
  const [title = "", body] =
    tool === "regent" ? [lines[0], lines.slice(1)] : [toolWords(tool), lines];
  const type = (words: string) => {
    const yes = affirmative(words);
    setState({ typed: words, at: yes === true ? YES : yes === false || !words ? NO : WHY });
  };

  useInput(
    (input, key) => {
      if (key.escape || (key.ctrl && input === "c")) return onStop();
      if (key.leftArrow || key.rightArrow || key.tab) {
        return setState({ at: (at + (key.leftArrow ? 2 : 1)) % 3, typed: "" });
      }
      // Without a word there is nothing to tell him yet.
      if (key.return) return at === WHY && !typed.trim() ? undefined : onAnswer(at === YES, typed);
      if (key.backspace || key.delete) return type(typed.slice(0, -1));
      if (input && !key.ctrl && !key.meta) type(typed + input);
    },
    { isActive },
  );

  return (
    <Panel
      title={COPY.asksFirst}
      width={(process.stdout.columns ?? 80) - 3}
      color={palette.gold}
      titleColor={palette.goldBright}
    >
      <Text bold color={palette.white}>
        {title}
      </Text>
      <Text color={palette.silver}>{(fits ? body : body.slice(0, 2)).join("\n")}</Text>
      {fits ? null : <Text color={palette.gold}>{COPY.allAbove}</Text>}
      {why ? <Text color={palette.grey}>{why}</Text> : null}
      <Box marginTop={1} gap={2}>
        {COPY.answers.map((answer, i) =>
          i === at ? (
            <Text key={answer} bold color="#111111" backgroundColor={palette.gold}>
              {plain ? `[${answer}]` : ` ${answer} `}
            </Text>
          ) : (
            <Text key={answer} color={palette.silver}>{` ${answer} `}</Text>
          ),
        )}
      </Box>
      {at === WHY ? (
        <Text>
          <Text color={palette.gold}>❯ </Text>
          <Text color={palette.white}>{typed}</Text>
          <Text color={palette.gold}>▌</Text>
        </Text>
      ) : null}
      <Text color={palette.grey}>{COPY.approveKeys}</Text>
    </Panel>
  );
}
