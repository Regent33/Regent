import { COPY } from "@app/config/brand.ts";
import { splitThinking, thinkingTime } from "@features/chat/domain/thinking.ts";
import type { TranscriptEntry } from "@features/chat/domain/transcript.ts";
import { fitsInCard } from "@features/chat/presentation/components/ApprovalCard.tsx";
import { AssistantText } from "@features/chat/presentation/components/AssistantText.tsx";
import { StepItem } from "@features/chat/presentation/components/StepItem.tsx";
import { palette } from "@shared/ui/tokens/theme.ts";
// Renders one committed transcript entry. Pure presentation: palette + copy
// only; the entry shape comes from the domain reducer.
import { Box, Text } from "ink";
import type { ReactNode } from "react";
import { actionLines } from "../../../../../../shared/contracts/actionLines.ts";

/** Your words have a bar in front of every line, also of the ones that wrap. */
const BAR = {
  ...{ topLeft: "", top: "", topRight: "", right: "" },
  ...{ bottomRight: "", bottom: "", bottomLeft: "", left: "▌" },
};

export function Yours({ children }: { readonly children: ReactNode }) {
  return (
    <Box
      borderStyle={BAR}
      borderTop={false}
      borderRight={false}
      borderBottom={false}
      borderColor={palette.teal}
      paddingLeft={1}
      paddingRight={2}
    >
      <Text bold color={palette.white}>
        {children}
      </Text>
    </Box>
  );
}

/** What Regent says: no box, his name on top. */
export function His({ named, children }: { named: boolean; children: ReactNode }) {
  return (
    <Box flexDirection="column" paddingX={2}>
      {named ? (
        <Text bold color={palette.tealBright}>
          ✦ Regent
        </Text>
      ) : null}
      {children}
    </Box>
  );
}

export function TranscriptItem({ entry }: { readonly entry: TranscriptEntry }) {
  switch (entry.kind) {
    case "user":
      return <Yours>{entry.text}</Yours>;
    case "assistant": {
      // Decide emptiness from the *rendered* content, not the raw text: a
      // mid-turn message that's only a stray/partial <think> tag strips to
      // nothing and must not leave a bare name.
      const { thinking, answer } = splitThinking(entry.text);
      if (!answer && !thinking) return null;
      return (
        <His named={entry.final}>
          <AssistantText text={entry.text} />
        </His>
      );
    }
    case "thought":
      return (
        <Text italic color={palette.grey}>
          {`  ${COPY.thoughtFor(thinkingTime(entry.ms))}`}
        </Text>
      );
    case "tool":
      return <StepItem {...entry} />;
    case "approvalAsk": {
      // A short one stands in its card, and in the answer to it; a long one is read here.
      const lines = actionLines(entry.action);
      if (fitsInCard(lines)) return null;
      return (
        <Box flexDirection="column" paddingLeft={2}>
          <Text color={palette.gold}>{COPY.approvalWarn(entry.tool)}</Text>
          <Text color={palette.silver}>{lines.join("\n")}</Text>
        </Box>
      );
    }
    case "approvalResolved":
      return (
        <Text color={palette.grey} wrap="truncate-end">
          {`  ${entry.approved ? COPY.approved(entry.what ?? "") : COPY.denied}`}
        </Text>
      );
    case "questionAsk":
      return <Text color={palette.gold}>{`  ${COPY.questionAsked(entry.count)}`}</Text>;
    case "questionResolved":
      return entry.cancelled ? (
        <Text color={palette.grey}>{`  ${COPY.questionCancelled}`}</Text>
      ) : (
        <Box flexDirection="column">
          {entry.lines.map((line) => (
            <Text key={line} color={palette.grey}>
              {line}
            </Text>
          ))}
        </Box>
      );
    case "outbound":
      return (
        <Text>
          <Text color={palette.teal}>{COPY.delivered(entry.target)}</Text>
          <Text color={palette.white}>: {entry.text}</Text>
        </Text>
      );
    case "note":
      return <Text color={palette.grey}>{entry.text}</Text>;
  }
}
