import { COPY } from "@app/config/brand.ts";
import { greetingSize, WelcomeCard } from "@app/presentation/WelcomeCard.tsx";
import { WelcomePanel } from "@app/presentation/WelcomePanel.tsx";
import type { TranscriptEntry } from "@features/chat/domain/transcript.ts";
import { TranscriptItem } from "@features/chat/presentation/components/TranscriptItem.tsx";
import { BrandHeader } from "@shared/ui/brand/BrandHeader.tsx";
import { palette } from "@shared/ui/tokens/theme.ts";
// The finished part of the chat, greeting first. <Static> prints each item
// once into the terminal's own scrollback, so `/focus` and `/timestamps`
// count from the moment they are switched on.
import { Box, Static, Text } from "ink";
import type { ComponentProps } from "react";

/** How the chat is shown; nothing about what is sent. */
export interface Look {
  /** `/focus`: your messages and Regent's replies, no tool lines. */
  readonly focus: boolean;
  /** `/timestamps`: when each message was said. */
  readonly times: boolean;
}

type StaticItem = { kind: "greeting" } | TranscriptEntry;

const said = (entry: TranscriptEntry) => entry.kind === "user" || entry.kind === "assistant";

export const hidden = (entry: TranscriptEntry, look: Look): boolean =>
  look.focus &&
  (entry.kind === "tool" ||
    entry.kind === "thought" ||
    (entry.kind === "assistant" && !entry.final));

export const clock = (now: Date): string =>
  now.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });

export function Transcript({
  entries,
  look,
  again,
  greeting,
}: {
  readonly entries: readonly TranscriptEntry[];
  readonly look: Look;
  /** Another chat in the same window: only the card that says which one. */
  readonly again: string;
  readonly greeting: ComponentProps<typeof WelcomePanel>;
}) {
  const items: StaticItem[] = [{ kind: "greeting" }, ...entries];
  const { logo, perSection } = again
    ? { logo: false, perSection: 0 }
    : greetingSize(process.stdout.rows ?? 24);
  return (
    <Static items={items}>
      {(item) => {
        if (item.kind === "greeting") {
          return (
            <Box key="greeting" flexDirection="column" paddingX={1}>
              {logo ? <BrandHeader /> : null}
              {perSection > 0 ? (
                <WelcomePanel {...greeting} perSection={perSection} />
              ) : (
                <WelcomeCard {...greeting} />
              )}
              <Box marginTop={1}>
                <Text bold color={palette.white}>
                  {again || COPY.welcome}
                </Text>
              </Box>
            </Box>
          );
        }
        if (hidden(item, look)) return <Box key={`e${item.id}`} />;
        return (
          <Box
            key={`e${item.id}`}
            flexDirection="column"
            paddingX={1}
            // Breathing room after each user message + AI reply (turns), while
            // tool/note lines stay compact.
            marginBottom={said(item) ? 1 : 0}
          >
            {look.times && said(item) ? (
              <Text color={palette.grey}>{clock(new Date())}</Text>
            ) : null}
            <TranscriptItem entry={item} />
          </Box>
        );
      }}
    </Static>
  );
}
