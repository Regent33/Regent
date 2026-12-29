import { matching } from "@app/cli/pick.ts";
import { asNamed, type Chat, listChats, nameOf, withWords } from "@features/sessions/data/chats.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { SelectList } from "@shared/ui/components/SelectList.tsx";
import { fmtTime } from "@shared/ui/time.ts";
import { palette } from "@shared/ui/tokens/theme.ts";
// `/resume`: your last chats to pick from; `/resume <title or id>` opens one.
import { Box, Text, useInput } from "ink";
import { useState } from "react";

const OFFERED = 20;

export function useResume(
  client: IRpcClient,
  current: string,
  note: (text: string) => void,
  open: (id: string) => void,
) {
  const [chats, setChats] = useState<readonly Chat[]>([]);
  const [at, setAt] = useState(0);
  const active = chats.length > 0;

  const run = async (typed: string): Promise<void> => {
    const listed = await listChats(client, typed ? 1000 : OFFERED + 1);
    if (!listed.ok) return note(`/resume: ${listed.error.message}`);
    const others = listed.value.filter((chat) => chat.session_id !== current);
    if (typed) {
      const found = matching(asNamed(others), typed);
      if (found[0] && found.length === 1) return open(found[0].id);
      return note(
        found.length === 0
          ? `there is no other chat "${typed}": /resume alone shows your last ones`
          : `"${typed}" can mean ${found.length} chats:\n${found.map((f) => `  ${f.id}  ${f.name ?? ""}`).join("\n")}`,
      );
    }
    if (others.length === 0) return note("there is no earlier chat yet");
    setAt(0);
    setChats(await withWords(client, others.slice(0, OFFERED)));
  };

  useInput(
    (input, key) => {
      if (key.escape || (key.ctrl && input === "c")) return setChats([]);
      if (key.upArrow) return setAt((n) => Math.max(0, n - 1));
      if (key.downArrow) return setAt((n) => Math.min(chats.length - 1, n + 1));
      const chosen = chats[at];
      if (key.return && chosen) {
        setChats([]);
        open(chosen.session_id);
      }
    },
    { isActive: active },
  );

  const rows = chats.map((chat) => ({
    label: nameOf(chat),
    hint: `${fmtTime(chat.last_activity_at ?? chat.started_at)} · ${chat.message_count} messages`,
  }));
  const view = active ? (
    <Box flexDirection="column">
      <Text color={palette.teal}>Which chat?</Text>
      <SelectList rows={rows} selected={at} />
      <Text color={palette.grey}> ↑↓ choose · Enter opens it · Esc stays here</Text>
    </Box>
  ) : null;
  return { run, active, view };
}
