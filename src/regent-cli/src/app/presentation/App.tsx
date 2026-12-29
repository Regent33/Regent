import { COPY } from "@app/config/brand.ts";
import { CHAT_SLASH, CLI_COMMAND_GROUPS } from "@app/config/commands.ts";
import { type Opened, useBootstrap } from "@app/presentation/useBootstrap.ts";
import { createRpcChatAdapter } from "@features/chat/data/rpcChatAdapter.ts";
import { ChatView } from "@features/chat/presentation/ChatView.tsx";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { BrandHeader } from "@shared/ui/brand/BrandHeader.tsx";
import { Panel } from "@shared/ui/components/Panel.tsx";
import { Spinner } from "@shared/ui/components/Spinner.tsx";
import { palette } from "@shared/ui/tokens/theme.ts";
import { useTerminalSize } from "@shared/ui/useTerminalSize.ts";
// Root shell (thin): a connect→ready/error state machine. On `connecting`/
// `error` it shows the brand header + status; on `ready` it hands off to the
// chat surface, which owns keyboard input from there.
import { Box, Text, useApp, useInput, useStdin } from "ink";
import { useEffect, useMemo, useState } from "react";

export function App({
  client,
  resumeSessionId,
  home,
  onFail,
}: {
  readonly client: IRpcClient;
  readonly resumeSessionId: string | undefined;
  readonly home: string;
  /** No chat could be opened: the reason stands there, and the program ends. */
  readonly onFail?: () => void;
}) {
  const { exit } = useApp();
  const { isRawModeSupported } = useStdin();
  const { columns } = useTerminalSize();
  // `/resume` and `/new` open another chat in this window.
  const [first] = useState<Opened>({ id: resumeSessionId });
  const [opened, open] = useState(first);
  const state = useBootstrap(client, opened);

  useEffect(() => {
    if (state.phase !== "error") return;
    onFail?.();
    exit();
  }, [state.phase, onFail, exit]);

  // The chat surface owns input once ready; before that, q / Esc / Ctrl-C abort.
  useInput(
    (input, key) => {
      if (input === "q" || key.escape || (key.ctrl && input === "c")) exit();
    },
    { isActive: Boolean(isRawModeSupported) && state.phase !== "ready" },
  );

  // Session-scoped chat port, built once the session exists.
  const port = useMemo(
    () => createRpcChatAdapter(client, state.sessionId),
    [client, state.sessionId],
  );

  if (state.phase === "ready") {
    return (
      <ChatView
        key={state.sessionId}
        again={opened === first ? "" : opened.id ? COPY.welcomeAgain : COPY.newChat}
        onResume={(id) => open({ id })}
        onNew={(begun) => open({ id: undefined, begun })}
        begun={opened.begun}
        client={client}
        port={port}
        sessionId={state.sessionId}
        model={state.model}
        unattended={state.unattended}
        before={state.before}
        cwd={process.cwd()}
        home={home}
        skills={state.skills}
        tools={state.tools}
        commandGroups={{ ...CLI_COMMAND_GROUPS, chat: CHAT_SLASH }}
      />
    );
  }

  return (
    <Box flexDirection="column" paddingX={1}>
      <BrandHeader />
      {state.phase === "connecting" && (
        <Box>
          <Spinner />
          <Text color={palette.grey}> {COPY.connecting}</Text>
        </Box>
      )}
      {state.phase === "error" && (
        <Panel title={COPY.errorTitle} width={columns - 2}>
          <Text color="red">{state.error}</Text>
          <Box marginTop={1}>
            <Text color={palette.grey}>{COPY.errorHint}</Text>
          </Box>
        </Panel>
      )}
    </Box>
  );
}
