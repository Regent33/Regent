// A turn's final reply against what was already shown of it. Pure.
import type { TranscriptEntry } from "@features/chat/domain/transcript.ts";

// Length of the shared leading run of two strings.
function commonPrefixLength(a: string, b: string): number {
  const n = Math.min(a.length, b.length);
  let i = 0;
  while (i < n && a[i] === b[i]) i++;
  return i;
}

// Whether the authoritative `final` reply supersedes an earlier in-turn streamed
// `partial`, so it's not shown twice. True for an exact prefix (streamed-then-
// extended) OR a long shared prefix — the model revised the same answer across
// tool rounds (e.g. added a reference), so it's not a byte-for-byte prefix.
function supersedes(final: string, partial: string): boolean {
  if (partial.length === 0) return false;
  if (final.startsWith(partial)) return true;
  return commonPrefixLength(final, partial) >= Math.max(24, Math.floor(partial.length * 0.5));
}

/** The transcript without the partial of `reply` this turn already showed: a
 * model may stream its answer, call a tool, then answer again. Only the most
 * recent assistant entry can be one, never a finished reply (an earlier round
 * of `/goal`) or an earlier turn's. */
export function withoutPartial(
  entries: readonly TranscriptEntry[],
  reply: string,
): readonly TranscriptEntry[] {
  for (let i = entries.length - 1; i >= 0; i--) {
    const e = entries[i];
    if (e?.kind === "user") break;
    if (e?.kind !== "assistant") continue; // skip tool/note entries between
    if (!e.final && supersedes(reply, e.text)) {
      return [...entries.slice(0, i), ...entries.slice(i + 1)];
    }
    break;
  }
  return entries;
}
