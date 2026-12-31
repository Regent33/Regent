// The git branch of a folder, read from the repository itself: starting git for it
// would hold up the chat.
import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";

const read = (path: string) => readFile(path, "utf8").catch(() => undefined);

/** Empty outside a repository, and when no branch is checked out. */
export async function branchOf(folder: string): Promise<string> {
  for (let at = resolve(folder); ; at = dirname(at)) {
    // A worktree has a file there that says where its own part is.
    const elsewhere = /^gitdir: (.+)/.exec((await read(resolve(at, ".git"))) ?? "")?.[1];
    const head = await read(resolve(at, elsewhere?.trim() ?? ".git", "HEAD"));
    if (head !== undefined) return /^ref: refs\/heads\/(.+)/.exec(head)?.[1]?.trim() ?? "";
    if (dirname(at) === at) return "";
  }
}
