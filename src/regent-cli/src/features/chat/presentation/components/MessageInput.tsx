import { matchSlash } from "@app/config/commands.ts";
import type { RefChoice } from "@features/chat/data/refChoices.ts";
import {
  applyKey,
  around,
  at,
  BINDINGS,
  type Composer,
  characterAt,
  EMPTY,
  PASTE_OFF,
  PASTE_ON,
} from "@features/chat/domain/composer.ts";
import { refAt } from "@features/chat/domain/refs.ts";
import { CommandMenu } from "@features/chat/presentation/components/CommandMenu.tsx";
import { palette, plain } from "@shared/ui/tokens/theme.ts";
import { useTerminalSize } from "@shared/ui/useTerminalSize.ts";
// A controlled multi-line input. The editing model (cursor, words, lines,
// paste) lives in ../../domain/composer.ts as pure functions; this file is the
// rendering and the wiring — history recall, the `/` picker, and the keys
// overlay. Typing `/` opens the picker: ↑/↓ select, ⇥ complete, ↵ run, esc close.
import { Box, Text, useInput } from "ink";
import { useEffect, useMemo, useRef, useState } from "react";

/** A longer message is shown around the cursor only. */
const SHOWN_LINES = 10;
const more = (lines: number, where: "above" | "below") => {
  if (lines === 0) return "";
  const said = `[${lines} more ${lines === 1 ? "line" : "lines"} ${where}]`;
  return where === "above" ? `${said}\n` : `\n${said}`;
};

interface MessageInputProps {
  readonly placeholder: string;
  readonly isActive: boolean;
  /** Words that come back into the box, before what stands there. */
  readonly putBack?: { readonly text: string } | undefined;
  /** The newest message that still waits to be sent, taken out of the queue. */
  readonly takeBack?: () => string | undefined;
  /** Enter always submits; the orchestrator routes by phase (send / queue while
   *  busy / answer an approval). */
  readonly onSubmit: (text: string) => void;
  /** What can follow an `@` that is being typed. */
  readonly refs: (typed: string) => readonly RefChoice[];
  /** Stops the answer that runs; undefined when none does. */
  readonly onStop: (() => void) | undefined;
  /** Ctrl-C with nothing to stop and nothing in the box, or Ctrl-D in an empty one. */
  readonly onLeave: () => void;
}

export function MessageInput(props: MessageInputProps) {
  const { placeholder, isActive, putBack, takeBack, onSubmit, onStop, onLeave, refs } = props;
  const [state, setState] = useState<Composer>(EMPTY);
  const { value, pos } = state;
  const { columns } = useTerminalSize();
  useEffect(() => {
    if (!putBack) return;
    setState((now) => {
      const text = [putBack.text, now.value].filter(Boolean).join("\n\n");
      return at(text, text.length);
    });
  }, [putBack]);
  const history = useRef<string[]>([]);
  // -1 = live draft; 0 = newest history entry, increasing = older.
  const [histCursor, setHistCursor] = useState(-1);
  // What was being written when the first older message was called up.
  const draft = useRef("");
  const [showKeys, setShowKeys] = useState(false);

  // Bracketed paste: the terminal wraps pasted text in markers, so a pasted
  // stack trace is one value instead of the first newline sending it and the
  // rest arriving as separate turns. Turned off again on unmount — leaving a
  // terminal in bracketed-paste mode is rude to whatever runs next.
  useEffect(() => {
    if (!isActive) return;
    process.stdout.write(`${PASTE_ON}`);
    return () => {
      process.stdout.write(`${PASTE_OFF}`);
    };
  }, [isActive]);

  const submit = (text: string) => {
    const trimmed = text.trim();
    if (!trimmed) return;
    if (
      !/^(?:\/\s*(?:regent\s+)?|regent\s+)mcp\b/i.test(trimmed) &&
      history.current.at(-1) !== trimmed
    )
      history.current.push(trimmed);
    setHistCursor(-1);
    setState(EMPTY);
    onSubmit(trimmed);
  };

  const recall = (delta: number) => {
    const h = history.current;
    // Its copy came up here, and the message itself went out as well.
    const back = delta === 1 && value === "" ? takeBack?.() : undefined;
    if (back !== undefined) {
      draft.current = "";
      setHistCursor(0);
      return setState(at(back, back.length));
    }
    if (h.length === 0) return;
    const next = histCursor + delta;
    if (next < -1 || next >= h.length) return;
    if (histCursor === -1) draft.current = value;
    setHistCursor(next);
    const text = next === -1 ? draft.current : (h[h.length - 1 - next] ?? "");
    setState(at(text, text.length));
  };

  // The picker: commands for a bare `/prefix` (no space yet), files for an `@`
  // before the cursor. It shows while there are matches and Esc hasn't dismissed
  // it. `selected` is clamped so a narrowing filter can't strand it.
  const [sel, setSel] = useState(0);
  const [dismissed, setDismissed] = useState(false);
  const slash = matchSlash(value);
  const ref = slash ? undefined : refAt(value, pos);
  const typed = ref?.typed;
  const files = useMemo(() => (typed === undefined ? [] : refs(typed)), [typed, refs]);
  const matches = slash?.map((c) => ({ ...c, name: `/${c.name}` })) ?? files;
  // Reset selection + un-dismiss when the typed command text changes — React's
  // "adjust state during render" pattern (no effect, resets before paint).
  const query = slash ? value : ref ? `@${ref.typed}` : "";
  const [prevQuery, setPrevQuery] = useState(query);
  if (query !== prevQuery) {
    setPrevQuery(query);
    setSel(0);
    setDismissed(false);
  }
  const menuOpen = !dismissed && matches.length > 0;
  const selected = Math.min(sel, Math.max(0, matches.length - 1));

  useInput(
    (input, key) => {
      if (key.ctrl && input === "c") {
        if (onStop) return onStop();
        if (value === "") return onLeave();
        setHistCursor(-1);
        return setState(EMPTY);
      }
      if (key.ctrl && input === "d" && value === "") return onLeave();
      if (showKeys) return setShowKeys(false); // any key closes the overlay
      // Picker open: arrows move the selection, ⇥ completes, ↵ runs the
      // highlighted command, esc dismisses — these take over from history/submit.
      if (menuOpen) {
        if (key.upArrow) return setSel((s) => Math.max(0, s - 1));
        if (key.downArrow) return setSel((s) => Math.min(matches.length - 1, s + 1));
        if (key.escape) return setDismissed(true);
        const enter = key.return && !key.meta && !key.shift;
        const file = files[selected];
        if (ref && file && (key.tab || enter)) {
          const before = value.slice(0, ref.from) + file.put;
          return setState(at(before + value.slice(pos), before.length));
        }
        const pick = matches[selected];
        if (pick && key.tab) return setState(at(`${pick.name} `, pick.name.length + 1));
        if (pick && enter) return submit(pick.name);
      }
      if (key.escape && onStop) return onStop();
      // `?` on an empty line asks what the keys are, rather than typing a `?`
      // nobody wants — the bindings were documented in a source comment only.
      if (input === "?" && value === "") return setShowKeys(true);

      const next = applyKey(state, input, key);
      if (next === "submit") return submit(value);
      if (next !== null) return setState(next);
      // Unhandled up/down: no line to move to, so they mean history.
      if (key.upArrow) return recall(1);
      if (key.downArrow) return recall(-1);
    },
    { isActive },
  );

  // A solid (non-blinking) block marks the cursor. It used to blink on a 530ms
  // timer, but that re-rendered Ink's live region twice a second — and every
  // live-region repaint is written at the bottom of the buffer, snapping the
  // terminal back down whenever you'd scrolled up to read history (the scroll
  // "glitch"). A static caret repaints only on real input/state changes.
  const view = around(value, pos, SHOWN_LINES);
  const under = characterAt(view.text, view.pos);
  const caretBlock = (ch: string) =>
    isActive && plain ? (
      <Text>▏{ch}</Text>
    ) : isActive ? (
      <Text color="#000000" backgroundColor={palette.teal}>
        {ch}
      </Text>
    ) : (
      <Text color={palette.white}>{ch}</Text>
    );

  if (showKeys) {
    return (
      <Box flexDirection="column">
        <Text color={palette.teal}>keys</Text>
        {BINDINGS.map(([keys, what]) => (
          <Text key={keys}>
            {"  "}
            <Text color={palette.white}>{keys.padEnd(16)}</Text>
            <Text color={palette.grey}>{what}</Text>
          </Text>
        ))}
        <Text color={palette.grey}> any key to close</Text>
      </Box>
    );
  }

  // The whole input is ONE <Text> (with the caret nested) so Ink wraps it as
  // continuous text: a long line flows onto the next row and the cursor tracks
  // across the wrap. (Three sibling <Text> in a row Box do NOT reflow — that
  // stranded the cursor on line 1 for multi-line input.)
  return (
    <Box flexDirection="column">
      {menuOpen ? <CommandMenu items={matches} selected={selected} /> : null}
      <Box
        borderStyle="round"
        borderColor={isActive ? palette.teal : palette.faint}
        paddingX={1}
        width={columns - 2}
      >
        <Text>
          <Text color={palette.tealBright}>❯ </Text>
          {value === "" ? (
            <>
              {caretBlock(" ")}
              <Text color={palette.grey}>{placeholder}</Text>
            </>
          ) : (
            <>
              <Text color={palette.grey}>{more(view.above, "above")}</Text>
              <Text color={palette.white}>{view.text.slice(0, view.pos)}</Text>
              {/* On a line break the caret shows as a space — painting the "\n"
                itself would swallow the break and collapse the two lines. */}
              {caretBlock(under.replace(/\n/g, " ") || " ")}
              <Text color={palette.white}>{view.text.slice(view.pos + under.length)}</Text>
              <Text color={palette.grey}>{more(view.below, "below")}</Text>
            </>
          )}
        </Text>
      </Box>
      {menuOpen ? (
        <Text color={palette.grey}>
          {ref
            ? " ↑↓ select · ↵ choose · esc dismiss"
            : " ↑↓ select · ⇥ complete · ↵ run · esc dismiss"}
        </Text>
      ) : null}
    </Box>
  );
}
