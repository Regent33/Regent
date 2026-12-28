// Every attachment is staged as `<id>-<name>` (a paste as `pasted-<id>-<name>`)
// so no two ever share a name: not in one draft, not across messages (the
// deacon writes `<session>/<name>` and would overwrite), and never with a
// model's own bare `chart.png`. People still see the name they chose.

/** `pasted-` (optional) plus a v4 UUID and the dash before the real name. */
export const ATTACHMENT_ID = /^(?:pasted-)?[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}-/i;

/** Last path segment of a path (either slash flavor). */
export const baseName = (path: string): string => path.split(/[/\\]/).at(-1) ?? path;

/** What a person reads for a staged name or path: the file name, no id. */
export const attachmentLabel = (nameOrPath: string): string => {
  const name = baseName(nameOrPath);
  return name.replace(ATTACHMENT_ID, '') || name;
};
