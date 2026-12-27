// Running a code block's commands from the chat: which blocks are commands, and
// what runs them. The runner comes from the page (a chat puts a terminal of its
// own under the block), so this part knows no terminal.
import { type ComponentType, createContext } from 'react';

export interface RunnerProps {
  readonly code: string;
  readonly onClose: () => void;
}

export interface Running {
  readonly Runner: ComponentType<RunnerProps>;
  /** False while an answer is still being written: a block may be half there. */
  readonly ready: boolean;
}

/** Nothing outside a chat: then no block offers to run. */
export const RunCode = createContext<Running | undefined>(undefined);

const SHELLS = new Set(['bash', 'sh', 'shell', 'zsh', 'powershell', 'pwsh', 'ps1', 'cmd', 'bat', 'batch']);
/** What stands before a command in a pasted session: `$ `, `> `, `PS C:\\x> `. */
const PROMPT = /^(?:\$|>|PS [^>]*>)\s+/;

/** The commands in a block, or nothing when it isn't one to run. A block with
 * no language counts when every line of it is a `regent` command. */
export function commandsOf(language: string, code: string): string | undefined {
  const lines = code.split('\n').map((line) => line.trimEnd());
  const said = lines.filter((line) => line.trim() !== '');
  if (said.length === 0) return undefined;
  // A session: the lines with a prompt are commands, the rest is what came back.
  const asked = said.filter((line) => PROMPT.test(line));
  if (asked.length > 0) return asked.map((line) => line.replace(PROMPT, '')).join('\n');
  if (SHELLS.has(language)) return said.every((line) => /^\s*(?:#|::|REM\b)/i.test(line)) ? undefined : lines.join('\n').trim();
  return said.every((line) => /^regent\s/.test(line.trim())) ? said.map((line) => line.trim()).join('\n') : undefined;
}
