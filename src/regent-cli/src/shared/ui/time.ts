// Epoch seconds → "YYYY-MM-DD HH:MM" in the user's own timezone.
//
// This existed three times as `new Date(e * 1000).toISOString().slice(0, 16)`,
// which is UTC. On this machine (UTC+8) a session started at 03:49 listed as
// "2026-07-28 19:49" — the day before, eight hours off, with nothing marking it
// as UTC. The deacon's log lines are local, so the two surfaces disagreed about
// when the same event happened.
export function fmtTime(epoch: number): string {
  const d = new Date(epoch * 1000);
  if (Number.isNaN(d.getTime())) return "-";
  const p = (n: number): string => String(n).padStart(2, "0");
  // Built from local getters rather than toLocaleString: the column is
  // width-sensitive, and locale formats vary in both length and field order.
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}`;
}

const DAY = 86_400_000;
const midnight = (ms: number): number => new Date(ms).setHours(0, 0, 0, 0);

/** `5 minutes ago`, `2 hours ago`, `yesterday`, `Sunday`, and further back the date. */
export function ago(epoch: number, now = Date.now()): string {
  const then = epoch * 1000;
  const minutes = Math.floor((now - then) / 60_000);
  if (minutes < 1) return "just now";
  if (minutes < 60) return minutes === 1 ? "a minute ago" : `${minutes} minutes ago`;
  const days = Math.round((midnight(now) - midnight(then)) / DAY);
  const hours = Math.floor(minutes / 60);
  if (days === 0) return hours === 1 ? "an hour ago" : `${hours} hours ago`;
  if (days === 1) return "yesterday";
  if (days < 7) return new Date(then).toLocaleDateString("en", { weekday: "long" });
  return fmtTime(epoch).slice(0, 10);
}
