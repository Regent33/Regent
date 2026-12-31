import { greetingSize, WelcomeCard } from "@app/presentation/WelcomeCard.tsx";
import { type Greeting, WelcomePanel } from "@app/presentation/WelcomePanel.tsx";
import type { TranscriptEntry } from "@features/chat/domain/transcript.ts";
import { TranscriptItem } from "@features/chat/presentation/components/TranscriptItem.tsx";
import { BrandHeader } from "@shared/ui/brand/BrandHeader.tsx";
import { palette } from "@shared/ui/tokens/theme.ts";
// The finished part of the chat, greeting first. <Static> prints each item
// once into the terminal's own scrollback, so `/focus` and `/timestamps`
// count from the moment they are switched on.
import { Box, Static, Text } from "ink";

/** How the chat is shown; nothing about what is sent. */
export interface Look {
  /** `/focus`: your messages and Regent's replies, no tool lines. */
  readonly focus: boolean;
  /** `/timestamps`: when each message was said. */
  readonly times: boolean;
}

type StaticItem = { kind: "greeting" } | TranscriptEntry;

const isEntry = (item: StaticItem): item is TranscriptEntry => item.kind !== "greeting";
export const said = (entry: TranscriptEntry) => entry.kind === "user" || entry.kind === "assistant";

export const hidden = (entry: TranscriptEntry, look: Look): boolean =>
  look.focus &&
  ((entry.kind === "tool" && entry.end !== "failed") ||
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
  readonly greeting: Greeting;
}) {
  const items: StaticItem[] = [{ kind: "greeting" }, ...entries];
  const { logo, panel } = again
    ? { logo: false, panel: false }
    : greetingSize(process.stdout.rows ?? 24, process.stdout.columns ?? 80);
  return (
    <Static items={items}>
      {(item, at) => {
        if (item.kind === "greeting") {
          return (
            <Box key="greeting" flexDirection="column" paddingX={1}>
              {logo ? <BrandHeader /> : null}
              {panel ? <WelcomePanel {...greeting} /> : <WelcomeCard {...greeting} />}
              {again ? (
                <Box marginTop={1}>
                  <Text bold color={palette.white}>
                    {again}
                  </Text>
                </Box>
              ) : null}
            </Box>
          );
        }
        if (hidden(item, look)) return <Box key={`e${item.id}`} />;
        // Room around what was said, while steps and notes stand close together.
        const before = items[at - 1];
        const apart = said(item) && before !== undefined && !(isEntry(before) && said(before));
        return (
          <Box
            key={`e${item.id}`}
            flexDirection="column"
            paddingX={1}
            marginTop={apart ? 1 : 0}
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
