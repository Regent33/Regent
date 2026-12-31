// Brand + all user-facing copy in one place (i18n-ready: components never
// hardcode strings). Persona per ADR-012: kind, thoughtful, warm, light emoji.

import { toolWords } from "@shared/utils/toolWords.ts";

export const BRAND = {
  name: "Regent .✦ ",
  version: "0.2.1",
  tagline: "a personal AI agent",
} as const;

export const COPY = {
  connecting: "Summoning Regent…",
  welcome: " ✧ Welcome! I'm Regent, at your service. 🤍",
  welcomeAgain: " ✧ Your earlier chat, where you left it.",
  modelLabel: "model",
  folderLabel: "folder",
  sessionLabel: "chat",
  canLabel: "has",
  canDo: (skills: number, tools: number) => `${tools} tools and ${skills} skills`,
  commandsTip: "Type / for every command, @ for a file or a page, ? for the keys.",
  errorTitle: "Regent couldn't open this chat",
  errorHint: "`regent doctor` looks for what is wrong.",
  noSuchChat: (id: string) =>
    `There is no chat with the number ${id}. See them all: regent sessions list --all`,

  // Chat surface
  inputPlaceholder: "Type a message…",
  queuePlaceholder: "type a follow-up; it goes out when this answer is done…",
  interruptPlaceholder: "type something new; it stops this answer (/queue on to wait)…",
  waits: (place: number, text: string) =>
    `⏳ waits (${place}): "${text}". It goes out when this answer is done; ↑ takes it back, /queue shows all`,
  queueCleared: (count: number) =>
    count === 0 ? "nothing was waiting" : `✕ ${count} waiting, taken out and not sent`,
  notSent: (text: string) => `↩ never sent, as you left before the answer was done:\n${text}`,
  waitingBack: "↩ not sent, as the answer didn't finish: what waited is back in the box",
  queueSet: (on: boolean) =>
    on
      ? "⏳ from now on a message waits until the answer is done"
      : "⚡ from now on a message stops the answer and is taken instead; /queue <message> still waits",
  queueNow: (on: boolean, waiting: readonly string[]) =>
    [
      on
        ? "⏳ while Regent works, a message waits (/queue off: it interrupts)"
        : "⚡ while Regent works, a message interrupts (/queue on: it waits)",
      ...waiting.map((text, i) => `  ${i + 1}. ${text.split("\n")[0]}`),
    ].join("\n"),
  approvePrompt: "Allow it? [y/N]",
  awaitingApproval: "awaiting your approval",
  thinking: "thinking… (Esc to stop)",
  cantStop:
    "⚠ Regent's engine doesn't answer, so this could not be stopped. /quit leaves the chat.",
  engineGone: "Regent's engine stopped. Start Regent again; this chat is kept.",
  exitAgain: "press the same keys again to exit",
  thinkingNow: (time: string) => `✻ Thinking ${time}`,
  thoughtFor: (time: string) => `✻ Thought for ${time} · /thinking to read it`,
  noThought: "no thinking to show yet",
  thinkingShown: "✻ showing Regent's thinking while it works",
  thinkingHidden: "✻ thinking is hidden; /thinking show brings it back",
  idleHint: "/quit to exit · Enter to send",
  approved: "✓ approved",
  denied: "✗ you said no, so it wasn't run",
  remembered: (what: string) => `✓ remembered: ${what}`,
  keepWhat: (what: string) => `Regent would like to remember: ${what}`,
  keepAsk: "Should he remember this? He had just read something you didn't write.",
  keepDone: "✓ remembered",
  keepNot: "✓ not remembered",
  keepGone: "it is decided already, or it waited too long",
  keepLater: "it waits: `regent memory pending` shows it",
  newChat: "A new chat. /resume goes back to an earlier one.",
  toolRunning: (tool: string) => `⚙ ${tool}…`,
  toolStep: (tool: string, agents: number) =>
    agents > 0
      ? `${toolWords(tool)} · ${agents} ${agents === 1 ? "agent" : "agents"}`
      : toolWords(tool),
  codeChecked: (passed: boolean, summary: string) =>
    `${passed ? "✓ the tests pass" : "✗ the tests don't pass"}${summary ? `: ${summary}` : ""}`,
  codeReverted: "↶ the tests stayed red, so the files are as they were before",
  moreLines: (n: number) => `… ${n} more ${n === 1 ? "line" : "lines"}; /diff shows all`,
  toolSnag: (tool: string) => `✗ ${toolWords(tool)}: that didn't work`,
  approvalWarn: (tool: string) => `⚠ Regent asks first (${toolWords(tool)}):`,
  delivered: (target: string) => `✉ delivered to ${target}`,
  // Only `finished` is good news; relaying a timed-out or cancelled job as done
  // is the laundering the job note's own text forbids.
  jobFinished: (label: string, state: string) =>
    `${state === "finished" ? "✅" : "⚠️"} ${label}: ${state}`,
  // Structured questions (the ask_user card)
  awaitingAnswer: "awaiting your answer",
  questionAsked: (n: number) =>
    n === 1 ? "⁇ Regent has a question" : `⁇ Regent has ${n} questions`,
  questionStep: (at: number, of: number) => (of === 1 ? "" : ` (${at} of ${of})`),
  questionCustomRow: "Something else…",
  questionCustomPrompt: "Type your answer…",
  questionCancelled: "✗ question dismissed",
  questionAnswer: (prompt: string, answer: string) => `  ${prompt} → ${answer}`,
  questionKeysSingle: "↑↓ move · 1-9 jump · ↵ choose · esc skip",
  questionKeysMulti: "↑↓ move · space toggle · 1-9 jump · ↵ submit · esc skip",
  questionPlaceholder: "answer below, or use the list above…",
  // `/goal`: after round `turn` of `of`, by what the check between rounds said.
  goalProgress: (turn: number, of: number) => ({
    going_on: (why: string) => `↻ not there yet (round ${turn} of ${of}): ${why}`,
    met: (why: string) => `✓ goal met: ${why}`,
    needs_you: (why: string) => `✋ stopped, this needs you: ${why}`,
    out_of_turns: (why: string) => `■ stopped after ${of} rounds; still missing: ${why}`,
  }),
  submitError: (message: string) =>
    /401|authenticat|unauthor/i.test(message)
      ? `⚠ ${message}\n  → your API key was rejected. Run \`regent setup\`, or set that provider's key with \`regent keys\`.`
      : `⚠ ${message}`,
} as const;
