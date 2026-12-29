// Opens a sign-in page in the person's own browser. Never through a shell: the
// address has `&` in it, and it came from another program.
import { spawn } from "node:child_process";
import { HELPER_FOLDER, program } from "@shared/infrastructure/helper.ts";

export async function openSignIn(href: string): Promise<void> {
  const url = new URL(href);
  if (
    url.protocol !== "https:" ||
    url.username ||
    url.password ||
    url.hash ||
    !url.searchParams.has("state")
  )
    throw Error("Unsafe sign-in URL");
  const windows = process.platform === "win32";
  const cmd = windows ? "rundll32" : process.platform === "darwin" ? "open" : "xdg-open";
  return new Promise((resolve, reject) => {
    const args = windows ? ["url.dll,FileProtocolHandler", url.href] : [url.href];
    const child = spawn(program(cmd), args, {
      cwd: HELPER_FOLDER,
      windowsHide: true,
      stdio: "ignore",
    });
    child.once("error", reject);
    child.once("spawn", () => {
      child.unref();
      resolve();
    });
  });
}
