// What stands behind a / command, in parts.

/** Shell-style tokenizer: whitespace splits, `"…"`/`'…'` group (quotes
 *  stripped) — create-style commands carry quoted, space-containing args. */
export function tokenize(line: string): string[] {
  const parts: string[] = [];
  let current = '';
  let quote: '"' | "'" | null = null;
  let any = false;
  for (const ch of line) {
    if (quote !== null) {
      if (ch === quote) quote = null;
      else current += ch;
    } else if (ch === '"' || ch === "'") {
      quote = ch;
      any = true;
    } else if (/\s/.test(ch)) {
      if (current !== '' || any) parts.push(current);
      current = '';
      any = false;
    } else {
      current += ch;
    }
  }
  if (current !== '' || any) parts.push(current);
  return parts;
}

/** `--key value` / `--key=value` flags + positionals from tokens. */
export function parseArgs(tokens: readonly string[]): {
  positionals: string[];
  flags: Record<string, string>;
} {
  const positionals: string[] = [];
  const flags: Record<string, string> = {};
  for (let i = 0; i < tokens.length; i++) {
    const t = tokens[i];
    if (t.startsWith('--')) {
      const eq = t.indexOf('=');
      if (eq > 2) {
        flags[t.slice(2, eq)] = t.slice(eq + 1);
      } else {
        const next = tokens[i + 1];
        if (next !== undefined && !next.startsWith('--')) {
          flags[t.slice(2)] = next;
          i++;
        } else {
          flags[t.slice(2)] = 'true';
        }
      }
    } else {
      positionals.push(t);
    }
  }
  return { positionals, flags };
}
