import { COPY } from "@app/config/brand.ts";
import type { SkillInfo, ToolInfo } from "@app/presentation/useBootstrap.ts";
import { refChoices } from "@features/chat/data/refChoices.ts";
import { expandRefs } from "@features/chat/data/refs.ts";
import type { ChatPort } from "@features/chat/domain/chatPort.ts";
import { tailLines } from "@features/chat/domain/markdownBlocks.ts";
import {
  createPromptQueue,
  dequeueOnIdle,
  enqueueIfBusy,
} from "@features/chat/domain/promptQueue.ts";
import { affirmative } from "@features/chat/domain/questionnaire.ts";
import { thinkingTime } from "@features/chat/domain/thinking.ts";
import type { TranscriptEntry } from "@features/chat/domain/transcript.ts";
import { runCommand } from "@features/chat/presentation/chatCommands.ts";
import { AssistantText } from "@features/chat/presentation/components/AssistantText.tsx";
import { MessageInput } from "@features/chat/presentation/components/MessageInput.tsx";
import { QuestionPrompt } from "@features/chat/presentation/components/QuestionPrompt.tsx";
import { StatusLine } from "@features/chat/presentation/components/StatusLine.tsx";
import { type Look, Transcript } from "@features/chat/presentation/components/Transcript.tsx";
import { useChat } from "@features/chat/presentation/useChat.ts";
import { useExitKey } from "@features/chat/presentation/useExitKey.ts";
import { useKeep } from "@features/chat/presentation/useKeep.tsx";
import { useLiveJobCount } from "@features/jobs/presentation/useLiveJobs.ts";
import { useMcpCommands } from "@features/mcp/cli/useMcpCommands.tsx";
import { useResume } from "@features/sessions/presentation/useResume.tsx";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { palette } from "@shared/ui/tokens/theme.ts";
import { useTerminalSize } from "@shared/ui/useTerminalSize.ts";
// The chat surface: committed transcript via <Static> (prints once, uses the
// terminal's native scrollback), with a live region below for in-flight
// streaming text, the status line, and the input. Owns keyboard input.
import { Box, Text, useApp, useStdin } from "ink";
import { useCallback, useEffect, useRef, useState } from "react";

interface ChatViewProps {
  readonly client: IRpcClient;
  readonly port: ChatPort;
  readonly sessionId: string;
  readonly before: readonly TranscriptEntry[];
  readonly model: string;
  readonly cwd: string;
  readonly home: string;
  readonly skills: readonly SkillInfo[];
  readonly tools: readonly ToolInfo[];
  readonly commandGroups: Record<string, readonly string[]>;
  readonly unattended: readonly string[];
  /** What to say on top when another chat in this window said welcome already. */
  readonly again?: string;
  readonly onResume: (sessionId: string) => void;
  readonly onNew: () => void;
}

export function ChatView({
  client,
  port,
  sessionId,
  before,
  model,
  cwd: startedIn,
  home,
  skills,
  tools,
  commandGroups,
  unattended,
  again = "",
  onResume,
  onNew,
}: ChatViewProps) {
  // `/worktree` moves the chat, so `@file:` and `/diff` follow it there.
  const [cwd, moveTo] = useState(startedIn);
  const [look, setLook] = useState<Look>({ focus: false, times: false });
  const { exit } = useApp();
  const { isRawModeSupported } = useStdin();
  const chat = useChat(port, sessionId, (text) => expandRefs(text, cwd, home), before);
  const { state, sendPrompt, interrupt, respond, pendingQuestion, answerQuestion } = chat;
  const { cancelQuestion, note } = chat;
  const mcp = useMcpCommands(client, note);
  const resume = useResume(client, sessionId, note, onResume);
  const liveJobs = useLiveJobCount(port);
  const asked = pendingQuestion !== null || mcp.active || resume.active;
  const keep = useKeep(client, sessionId, state.phase === "idle" && !asked, note);

  // Only ONE useInput may be live at a time or the card's arrows would also
  // scroll MessageInput's history. The card owns the keyboard while a question
  // is up; picking "Something else" (or a `text` question, which has no rows)
  // hands it back so the answer is typed in the input that already knows about
  // paste, history and multi-line.
  // Keyed by question id rather than a boolean reset by an effect: when the
  // stepper advances, a flag left over from the previous question no longer
  // matches, so the next card gets the keyboard with nothing to clean up.
  const [typingFor, setTypingFor] = useState<string | null>(null);
  const cardHasKeyboard =
    pendingQuestion !== null &&
    pendingQuestion.question.kind !== "text" &&
    typingFor !== pendingQuestion.question.id;

  // Prompts typed while a turn is busy are queued (not dropped) and flushed
  // FIFO once it goes idle — so the user can keep typing mid-thinking.
  const queue = useRef(createPromptQueue());
  useEffect(() => {
    const next = dequeueOnIdle(queue.current, state.phase);
    if (next !== undefined) sendPrompt(next);
  }, [state.phase, sendPrompt]);

  const handleSubmit = (text: string) => {
    const trimmed = text.trim();
    // Slash commands and `regent …` typed in chat run as commands, never sent
    // to the model. `/<cmd>` and `regent <cmd>` route to the same handler.
    if (trimmed.startsWith("/")) return command(trimmed.slice(1));
    const regent = /^regent\s+(.+)/i.exec(trimmed);
    if (regent) return command(regent[1] ?? "");
    if (pendingQuestion) return answerQuestion({ kind: "text", text: trimmed });
    if (state.phase === "approving") {
      // Words that are neither yes nor no travel along: why not, or the answer
      // to a question that came as text.
      const yes = affirmative(trimmed);
      return respond(yes === true, yes === undefined ? trimmed : undefined);
    }
    deliver(trimmed);
  };

  // Sent now, or queued behind the running turn.
  const deliver = (text: string) => {
    const position = enqueueIfBusy(queue.current, state.phase, text);
    if (position !== undefined) {
      return note(`⏳ queued (${position}): it goes out when this answer is done`);
    }
    sendPrompt(text);
  };
  const command = (line: string) =>
    /^\s*(?:regent\s+)?mcp(?:\s|$)/i.test(line)
      ? mcp.run(line, state.phase === "idle" && !pendingQuestion)
      : runCommand(line, {
          ...chat,
          ...{ port, cwd, home, look, exit, deliver, moveTo, setLook },
          resume: resume.run,
          startNew: () => {
            if (state.phase !== "idle") stop();
            onNew();
          },
        });

  const refs = useCallback((typed: string) => refChoices(typed, cwd, home), [cwd, home]);
  const leaving = useExitKey(exit);
  // Asked to stop, and the engine hasn't yet: Ctrl-C leaves without it.
  const [stopping, setStopping] = useState(false);
  if (stopping && state.phase === "idle") setStopping(false);
  const stop = () => {
    setStopping(true);
    // Tell the deacon the card is gone before interrupting, so its parked
    // waiter resolves now instead of sitting out the 120s approval timeout.
    if (pendingQuestion) cancelQuestion();
    interrupt();
  };

  // Full-width rule that frames the input (Claude-style), reactive to resize.
  const { columns, rows } = useTerminalSize();
  const rule = "─".repeat(Math.max(1, columns - 2));

  // Live streaming preview: only the last few lines. The live region is redrawn
  // in place by Ink; if it ever grows taller than the viewport, Ink can't erase
  // it and spills duplicates into scrollback (the doubled long reply). Bounding
  // it keeps it small — the full reply renders framed once it commits to <Static>.
  const previewMax = Math.max(3, Math.min(10, rows - 12));
  const streamingPreview = tailLines(state.streaming, previewMax);

  return (
    <Box flexDirection="column">
      <Transcript
        entries={state.entries}
        look={look}
        again={again}
        greeting={{ model, cwd: startedIn, sessionId, skills, tools, commandGroups }}
      />

      <Box flexDirection="column" paddingX={1} marginTop={1}>
        {state.thinking && !look.focus ? (
          <Box flexDirection="column">
            <Text italic color={palette.tealDim}>
              {COPY.thinkingNow(thinkingTime(state.thinking.ms))}
            </Text>
            <Text italic color={palette.grey}>
              {tailLines(state.thinking.text.trim().slice(-2 * columns), 3)}
            </Text>
          </Box>
        ) : null}
        {state.streamingActive && state.streaming.length > 0 ? (
          <Box flexDirection="column">
            <Text bold color={palette.gold}>
              ✦ Regent
            </Text>
            <AssistantText text={streamingPreview} />
          </Box>
        ) : null}
        {pendingQuestion ? (
          <Box flexDirection="column" marginBottom={1}>
            <QuestionPrompt
              key={pendingQuestion.question.id}
              question={pendingQuestion.question}
              step={pendingQuestion.step}
              total={pendingQuestion.total}
              isActive={Boolean(isRawModeSupported) && cardHasKeyboard}
              onAnswer={answerQuestion}
              onCustom={() => setTypingFor(pendingQuestion.question.id)}
              onSkip={() => answerQuestion({ kind: "skipped" })}
              onStop={stop}
            />
          </Box>
        ) : null}
        <StatusLine
          phase={state.phase}
          model={state.model || model}
          contextTokens={state.contextTokens}
          maxContextTokens={state.maxContextTokens}
          unattended={unattended}
          jobs={liveJobs}
        />
        <Text color={palette.tealDim}>{rule}</Text>
        {mcp.view}
        {resume.view}
        {keep.view}
        <MessageInput
          placeholder={
            pendingQuestion
              ? cardHasKeyboard
                ? COPY.questionPlaceholder
                : COPY.questionCustomPrompt
              : state.phase === "approving"
                ? COPY.approvePrompt
                : state.phase === "busy"
                  ? COPY.queuePlaceholder
                  : COPY.inputPlaceholder
          }
          isActive={
            Boolean(isRawModeSupported) &&
            !(cardHasKeyboard || mcp.active || resume.active || keep.active)
          }
          onSubmit={handleSubmit}
          refs={refs}
          onStop={state.phase === "idle" || stopping ? undefined : stop}
          onLeave={leaving.press}
        />
        <Text color={palette.tealDim}>{rule}</Text>
        {leaving.armed ? <Text color={palette.grey}>{COPY.exitAgain}</Text> : null}
      </Box>
    </Box>
  );
}
