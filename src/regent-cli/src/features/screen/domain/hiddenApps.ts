// The apps kept out of Regent's pictures (`tools.hidden_apps`). Names are
// compared the way the engine does: letters and digits only, no `.exe`.
const plain = (name: string): string =>
  name
    .trim()
    .toLowerCase()
    .replace(/\.exe$/, "")
    .replace(/[^\p{L}\p{N}]/gu, "");

/** `apps` with `name`; null when the name could never match a window. */
export function hideApp(apps: readonly string[], name: string): string[] | null {
  if (plain(name) === "") return null;
  if (apps.some((app) => plain(app) === plain(name))) return [...apps];
  return [...apps, name.trim()];
}

/** `apps` without `name`; null when it isn't there. */
export function unhideApp(apps: readonly string[], name: string): string[] | null {
  const left = apps.filter((app) => plain(app) !== plain(name));
  return left.length === apps.length ? null : left;
}
