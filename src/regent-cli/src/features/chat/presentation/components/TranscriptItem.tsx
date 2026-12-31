import { COPY } from "@app/config/brand.ts";
import { splitThinking, thinkingTime } from "@features/chat/domain/thinking.ts";
import type { TranscriptEntry } from "@features/chat/domain/transcript.ts";
import { AssistantFrame } from "@features/chat/presentation/components/AssistantFrame.tsx";
import { AssistantText } from "@features/chat/presentation/components/AssistantText.tsx";
import { StepItem } from "@features/chat/presentation/components/StepItem.tsx";
import { palette } from "@shared/ui/tokens/theme.ts";
// Renders one committed transcript entry. Pure presentation — palette + copy
// only; the entry shape comes from the domain reducer.
import { Box, Text } from "ink";
import { actionLines } from "../../../../../../shared/contracts/actionLines.ts";

export function TranscriptItem({ entry }: { readonly entry: TranscriptEntry }) {
  switch (entry.kind) {
    case "user":
      return (
        <Text>
          <Text color={palette.teal}>❯ </Text>
          <Text color={palette.white}>{entry.text}</Text>
        </Text>
      );
    case "assistant": {
      // Decide emptiness from the *rendered* content, not the raw text: a
      // mid-turn message that's only a stray/partial <think> tag strips to
      // nothing and must not draw an empty box. Frame only the final reply
      // (Hermes shows one box per turn); mid-turn preambles render plain.
      // Frame every non-empty assistant message — preambles ("on it, searching…")
      // and the final reply alike — so each gets the top/bottom outline. Decide
      // emptiness from the rendered content so a stray/partial <think> that strips
      // to nothing never draws an empty box.
      const { thinking, answer } = splitThinking(entry.text);
      if (!answer && !thinking) return null;
      return (
        <AssistantFrame>
          <AssistantText text={entry.text} />
        </AssistantFrame>
      );
    }
    case "thought":
      return (
        <Text italic color={palette.grey}>
          {COPY.thoughtFor(thinkingTime(entry.ms))}
        </Text>
      );
    case "tool":
      return <StepItem {...entry} />;
    case "toolError":
      return <Text color={palette.grey}> {COPY.toolSnag(entry.tool)}</Text>;
    case "approvalAsk":
      return (
        <Box flexDirection="column">
          <Text color={palette.teal}>{COPY.approvalWarn(entry.tool)}</Text>
          <Text color={palette.white}> {actionLines(entry.action).join("\n ")}</Text>
          {entry.why && <Text color={palette.grey}> {entry.why}</Text>}
        </Box>
      );
    case "approvalResolved":
      return <Text color={palette.grey}> {entry.approved ? COPY.approved : COPY.denied}</Text>;
    case "questionAsk":
      return <Text color={palette.gold}>{COPY.questionAsked(entry.count)}</Text>;
    case "questionResolved":
      return entry.cancelled ? (
        <Text color={palette.grey}> {COPY.questionCancelled}</Text>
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
