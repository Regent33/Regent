import { COPY } from "@app/config/brand.ts";
import { tailLines } from "@features/chat/domain/markdownBlocks.ts";
import { thinkingTime } from "@features/chat/domain/thinking.ts";
import type { ChatState } from "@features/chat/domain/transcript.ts";
import { AssistantText } from "@features/chat/presentation/components/AssistantText.tsx";
import { RunningSteps } from "@features/chat/presentation/components/StepItem.tsx";
import { His } from "@features/chat/presentation/components/TranscriptItem.tsx";
import { type LiveJob, progress } from "@features/jobs/domain/liveJobs.ts";
import { palette } from "@shared/ui/tokens/theme.ts";
// What is still moving, right below the finished part of the chat: his thinking, the
// answer as it is written, the steps at work and the background jobs.
import { Box, Text } from "ink";
import { useEffect, useState } from "react";

const MOST_JOBS = 2;

interface LiveRegionProps {
  readonly state: ChatState;
  readonly jobs: readonly LiveJob[];
  readonly focus: boolean;
  readonly columns: number;
  readonly rows: number;
}

export function LiveRegion({ state, jobs, focus, columns, rows }: LiveRegionProps) {
  const now = useClock(state.running.length > 0);
  const moving = state.running.length > 0 || state.streamingActive || state.thinking !== null;
  // The live region is redrawn in place by Ink; if it ever grows taller than the
  // viewport, Ink can't erase it and spills duplicates into scrollback (the doubled
  // long reply). The full reply is printed once it commits to <Static>.
  const most = Math.max(3, Math.min(10, rows - 14));
  return (
    <>
      {state.thinking && !focus ? (
        <Box flexDirection="column" paddingLeft={2}>
          <Text italic color={palette.tealDim}>
            {COPY.thinkingNow(thinkingTime(state.thinking.ms))}
          </Text>
          <Text italic color={palette.grey}>
            {tailLines(state.thinking.text.trim().slice(-2 * columns), 3)}
          </Text>
        </Box>
      ) : null}
      {state.streamingActive && state.streaming.length > 0 ? (
        <His named>
          <AssistantText text={tailLines(state.streaming, most)} />
        </His>
      ) : null}
      {/* While he asks first, the step he asks for isn't running. */}
      {focus || state.phase === "approving" ? null : (
        <RunningSteps steps={state.running} now={now} />
      )}
      {jobs.length > 0 ? (
        <Box flexDirection="column" marginTop={moving ? 1 : 0} marginBottom={1} paddingLeft={2}>
          {jobs.slice(0, MOST_JOBS).map((job, i) => (
            <Text key={job.id} wrap="truncate-end">
              <Text color={palette.tealBright}>◐ </Text>
              <Text color={palette.silver}>{job.label}</Text>
              <Text color={palette.grey}>{`   ${progress(job, Date.now())}`}</Text>
              {i === 0 ? <Text color={palette.faint}>{`      ${COPY.jobsTip}`}</Text> : null}
            </Text>
          ))}
        </Box>
      ) : null}
    </>
  );
}

/** The time, each second while something runs. */
function useClock(on: boolean): number {
  const [now, setNow] = useState(Date.now);
  useEffect(() => {
    if (!on) return;
    const id = setInterval(() => setNow(Date.now()), 1000);
    return () => clearInterval(id);
  }, [on]);
  return now;
}
