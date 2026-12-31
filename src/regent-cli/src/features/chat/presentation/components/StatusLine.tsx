import type { ChatPhase } from "@features/chat/domain/transcript.ts";
import type { Setting } from "@features/chat/presentation/useSetting.ts";
import { Spinner } from "@shared/ui/components/Spinner.tsx";
import { palette, plain } from "@shared/ui/tokens/theme.ts";
// The line above the message box: who answers, how full the chat is, where he
// works, and anything less guarded than usual.
import { Text } from "ink";
import { type ReactNode, useEffect, useRef, useState } from "react";
import { modelName } from "../../../../../../shared/contracts/modelName.ts";

interface StatusLineProps {
  readonly phase: ChatPhase;
  readonly model: string;
  readonly contextTokens: number;
  readonly maxContextTokens: number;
  readonly folder: string;
  readonly branch: string;
  readonly setting: Setting;
  readonly jobs: number;
}

const BAR = 10;

/** Seconds since the turn went busy; freezes at the last value once idle. */
function useElapsed(active: boolean): number {
  const [secs, setSecs] = useState(0);
  const start = useRef<number | null>(null);
  useEffect(() => {
    if (!active) return;
    start.current = Date.now();
    setSecs(0);
    const id = setInterval(() => {
      if (start.current) setSecs(Math.floor((Date.now() - start.current) / 1000));
    }, 1000);
    return () => clearInterval(id);
  }, [active]);
  return secs;
}

export function StatusLine(props: StatusLineProps) {
  const { phase, model, contextTokens, maxContextTokens, folder, branch, setting, jobs } = props;
  const elapsed = useElapsed(phase === "busy");
  const share = maxContextTokens > 0 ? Math.min(1, contextTokens / maxContextTokens) : 0;
  const filled = Math.round(share * BAR);
  const part = (key: string, content: ReactNode) => (
    <Text key={key}>
      <Text color={palette.faint}>{"  │ "}</Text>
      {content}
    </Text>
  );
  return (
    <Text wrap="truncate-end">
      {phase === "busy" ? <Spinner /> : <Text color={palette.tealBright}>✦</Text>}
      <Text bold color={palette.white}>{` ${modelName(model) || "Regent"}`}</Text>
      {setting.effort ? <Text color={palette.grey}>{`  ${setting.effort}`}</Text> : null}
      {elapsed > 0 ? <Text color={palette.grey}>{`  ${elapsed}s`}</Text> : null}
      {maxContextTokens > 0
        ? part(
            "context",
            <>
              <Text color={palette.teal}>{"━".repeat(filled)}</Text>
              <Text color={palette.faint}>{(plain ? "·" : "━").repeat(BAR - filled)}</Text>
              <Text color={palette.grey}>{` ${Math.round(share * 100)}%`}</Text>
            </>,
          )
        : null}
      {part(
        "folder",
        <>
          <Text color={palette.grey}>{folder}</Text>
          {branch ? <Text color={palette.teal}>{` ${branch}`}</Text> : null}
        </>,
      )}
      {setting.auto ? part("auto", <Text color={palette.teal}>Auto</Text>) : null}
      {jobs > 0
        ? part(
            "jobs",
            <Text color={palette.tealBright}>{jobs === 1 ? "1 job" : `${jobs} jobs`}</Text>,
          )
        : null}
      {/* Always visible: an unguarded session should not be a surprise. */}
      {setting.unguarded.length > 0 ? (
        <Text bold color={palette.gold}>{`  ⚠ ${setting.unguarded.join(" · ")}`}</Text>
      ) : null}
    </Text>
  );
}
