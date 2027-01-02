import { basename } from "node:path";
import { COPY } from "@app/config/brand.ts";
import type { SkillInfo, ToolInfo } from "@app/presentation/useBootstrap.ts";
import { branchOf } from "@features/chat/data/branch.ts";
import { refChoices } from "@features/chat/data/refChoices.ts";
import { expandRefs } from "@features/chat/data/refs.ts";
import type { ChatPort } from "@features/chat/domain/chatPort.ts";
import { affirmative } from "@features/chat/domain/questionnaire.ts";
import type { TranscriptEntry } from "@features/chat/domain/transcript.ts";
import { runCommand } from "@features/chat/presentation/chatCommands.ts";
import { ApprovalCard } from "@features/chat/presentation/components/ApprovalCard.tsx";
import { LiveRegion } from "@features/chat/presentation/components/LiveRegion.tsx";
import { MessageInput } from "@features/chat/presentation/components/MessageInput.tsx";
import { QuestionPrompt } from "@features/chat/presentation/components/QuestionPrompt.tsx";
import { StatusLine } from "@features/chat/presentation/components/StatusLine.tsx";
import { type Look, said, Transcript } from "@features/chat/presentation/components/Transcript.tsx";
import { useChat } from "@features/chat/presentation/useChat.ts";
import { useContextPanel } from "@features/chat/presentation/useContextPanel.tsx";
import { useExitKey } from "@features/chat/presentation/useExitKey.ts";
import { useKeep } from "@features/chat/presentation/useKeep.tsx";
import { callsOwn, useOwnCommands } from "@features/chat/presentation/useOwnCommands.ts";
import { type Setting, useSetting } from "@features/chat/presentation/useSetting.ts";
import { useWaiting } from "@features/chat/presentation/useWaiting.ts";
import { useLiveJobs } from "@features/jobs/presentation/useLiveJobs.ts";
import { useMcpCommands } from "@features/mcp/cli/useMcpCommands.tsx";
import type { GoOn } from "@features/sessions/data/goOn.ts";
import { useResume } from "@features/sessions/presentation/useResume.tsx";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { palette } from "@shared/ui/tokens/theme.ts";
import { useTerminalSize } from "@shared/ui/useTerminalSize.ts";
// The chat surface: the finished part via <Static> (printed once, into the terminal's
// own scrollback), below it what still moves, the status line and the message box.
import { Box, Text, useApp, useStdin } from "ink";
import { useCallback, useEffect, useState } from "react";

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
  readonly setting: Setting;
  /** The last chats, offered in the welcome of a new one. */
  readonly recent: readonly GoOn[];
  readonly branch: string;
  /** What to say on top when a chat in this window said welcome already. */
  readonly again?: string;
  readonly onResume: (sessionId: string) => void;
  /** With what still waited to be sent here. */
  readonly onNew: (waiting: string) => void;
  /** What waited in the chat before this one. */
  readonly begun?: string | undefined;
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
  setting: atStart,
  recent,
  branch: startedOn,
  again = "",
  onResume,
  onNew,
  begun,
}: ChatViewProps) {
  const [cwd, moveTo] = useState(startedIn); // by `/worktree`
  const [look, setLook] = useState<Look>({ focus: false, times: false });
  const { exit: leave } = useApp();
  const { isRawModeSupported } = useStdin();
  const chat = useChat(port, sessionId, (text) => expandRefs(text, cwd, home), before);
  const { state, interrupt, respond, pendingQuestion, answerQuestion, cancelQuestion, note } = chat;
  const waiting = useWaiting(client, chat, begun);
  const { deliver, queue, putBack, interrupts } = waiting;
  const exit = () => {
    const unsent = waiting.takeAll();
    if (unsent === "") return leave();
    note(COPY.notSent(unsent));
    setTimeout(leave, 50); // once it is drawn
  };
  const mcp = useMcpCommands(client, note);
  const resume = useResume(client, sessionId, note, onResume);
  const context = useContextPanel(port, state, state.model || model, note);
  const jobs = useLiveJobs(port);
  const asked = pendingQuestion !== null || mcp.active || resume.active || context.active;
  const setting = useSetting(client, atStart, state.entries.length);
  const [branch, setBranch] = useState(startedOn);
  useEffect(() => {
    if (cwd !== startedIn) void branchOf(cwd).then(setBranch);
  }, [cwd, startedIn]);
  const keep = useKeep(client, sessionId, state.phase === "idle" && !asked, note);
  const approval = state.phase === "approving" ? state.approval : null;
  // Only ONE useInput may be live: the card's, or the input's for "Something else".
  const [typingFor, setTypingFor] = useState<string | null>(null);
  const cardHasKeyboard =
    pendingQuestion !== null &&
    pendingQuestion.question.kind !== "text" &&
    typingFor !== pendingQuestion.question.id;

  const handleSubmit = (text: string) => {
    const trimmed = text.trim();
    // `/<cmd>` and `regent <cmd>` are commands, never sent to the model.
    if (trimmed.startsWith("/")) return command(trimmed.slice(1));
    const regent = /^regent\s+(.+)/i.exec(trimmed);
    if (regent) return command(regent[1] ?? "");
    if (pendingQuestion) return answerQuestion({ kind: "text", text: trimmed });
    if (approval) {
      // Words that are neither yes nor no travel along.
      const yes = affirmative(trimmed);
      return respond(yes === true, yes === undefined ? trimmed : undefined);
    }
    // The welcome's "Go on with 1, 2, 3", before anything was said.
    const chosen = /^[1-3]$/.test(trimmed) && !again ? recent[Number(trimmed) - 1] : undefined;
    if (chosen && !state.entries.some((entry) => entry.kind === "user")) {
      return onResume(chosen.id);
    }
    if (/^(exit|quit)$/i.test(trimmed)) return exit();
    deliver(trimmed);
  };

  const own = useOwnCommands(client, sessionId, state.entries.length);
  const command = (line: string) =>
    callsOwn(line, own)
      ? deliver(`/${line}`)
      : /^\s*(?:regent\s+)?mcp(?:\s|$)/i.test(line)
        ? mcp.run(line, state.phase === "idle" && !pendingQuestion)
        : runCommand(line, {
            ...chat,
            ...{ port, cwd, home, look, exit, deliver, queue, moveTo, setLook },
            resume: resume.run,
            context,
            startNew: () => {
              if (state.phase !== "idle") stop();
              onNew(waiting.takeAll());
            },
          });

  const refs = useCallback((typed: string) => refChoices(typed, cwd, home), [cwd, home]);
  const leaving = useExitKey(exit);
  // Asked to stop, and the engine hasn't yet: Ctrl-C leaves without it.
  const [stopping, setStopping] = useState(false);
  if (stopping && state.phase === "idle") setStopping(false);
  const stop = () => {
    setStopping(true);
    // First the card, or its parked waiter sits out the 120s approval timeout.
    if (pendingQuestion) cancelQuestion();
    interrupt();
  };

  const { columns, rows } = useTerminalSize();
  const last = state.entries.at(-1);
  const placeholder = pendingQuestion
    ? cardHasKeyboard
      ? COPY.questionPlaceholder
      : COPY.questionCustomPrompt
    : COPY.boxSays[approval ? "approving" : state.phase === "busy" ? "busy" : "idle"](interrupts);

  return (
    <Box flexDirection="column">
      <Transcript
        entries={state.entries}
        look={look}
        again={again}
        greeting={{
          model,
          cwd: startedIn,
          branch: startedOn,
          setting: atStart,
          skills,
          tools,
          recent,
        }}
      />

      <Box flexDirection="column" paddingX={1} marginTop={last && said(last) ? 0 : 1}>
        <LiveRegion state={state} jobs={jobs} focus={look.focus} columns={columns} rows={rows} />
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
        {approval ? (
          <ApprovalCard
            key={approval.card + approval.action}
            {...approval}
            isActive={Boolean(isRawModeSupported)}
            onAnswer={(yes, words) => (words ? handleSubmit(words) : respond(yes))}
            onStop={stop}
          />
        ) : null}
        {mcp.view}
        {resume.view}
        {context.view}
        {keep.view}
        <StatusLine
          phase={state.phase}
          model={state.model || model}
          contextTokens={state.contextTokens}
          maxContextTokens={state.maxContextTokens}
          folder={basename(cwd) || cwd}
          branch={branch}
          setting={setting}
          jobs={jobs.length}
        />
        <MessageInput
          placeholder={placeholder}
          isActive={
            Boolean(isRawModeSupported) &&
            !(
              cardHasKeyboard ||
              approval ||
              mcp.active ||
              resume.active ||
              context.active ||
              keep.active
            )
          }
          putBack={putBack}
          takeBack={waiting.takeBack}
          onSubmit={handleSubmit}
          refs={refs}
          own={own}
          onStop={state.phase === "idle" || stopping ? undefined : stop}
          onLeave={leaving.press}
        />
        {leaving.armed ? <Text color={palette.grey}>{COPY.exitAgain}</Text> : null}
      </Box>
    </Box>
  );
}
