// Where a diagram block ends. The model sometimes opens one, writes the whole
// spec and forgets to close it, so its answer lands inside the block: nothing
// was drawn and the words were lost (owner, 2026-12-22). The voice server's
// `FenceGate` (`regent-voice-server/src/domain/fence.rs`) speaks by the same rule.

/** Index of the `}` that closes the object opening at `start`, or -1 if it never
 * closes (still streaming / broken). String-aware: a brace inside a JSON string
 * does not open or close the object. */
export function objectEnd(s: string, start: number): number {
  let depth = 0;
  let inStr = false;
  let esc = false;
  for (let i = start; i < s.length; i++) {
    const ch = s[i];
    if (inStr) {
      if (esc) esc = false;
      else if (ch === '\\') esc = true;
      else if (ch === '"') inStr = false;
    } else if (ch === '"') inStr = true;
    else if (ch === '{') depth += 1;
    else if (ch === '}' && --depth === 0) return i;
  }
  return -1;
}

/** The reply with a forgotten closing fence put back between the spec and the
 * words after it. A fence that came late, after those words, is dropped. */
export function closeSpecFence(reply: string): string {
  const open = /```(?:present|json)?\s*(?=\{)/i.exec(reply);
  if (!open) return reply;
  const start = open.index + open[0].length;
  const end = objectEnd(reply, start) + 1;
  if (end === 0 || !reply.slice(start, end).includes('"type"')) return reply;
  const rest = reply.slice(end);
  // A stray brace or comma is still the block; so is more JSON, or its fence.
  const next = /[^\s},]/.exec(rest);
  if (!next || '`{['.includes(next[0])) return reply;
  const late = (rest.match(/```/g)?.length ?? 0) % 2 === 1;
  const words = rest.slice(next.index);
  return `${reply.slice(0, end)}\n\`\`\`\n${late ? words.replace(/\s*```/, '') : words}`;
}
