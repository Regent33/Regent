// The engine writes one sentence for the App and the terminal alike, and names
// the App's pages in it. In a terminal the way there is a command.

const COMMAND: Record<string, string> = {
  Model: "regent model set",
  Voice: "regent voice",
  Memory: "regent memory",
};
const PAGE = `Settings(?: →|,) (API [Kk]eys|${Object.keys(COMMAND).join("|")})`;

export function inTerminal(text: string): string {
  const command = (page: string) => `\`${COMMAND[page] ?? "regent keys set"}\``;
  return (
    text
      .replace(/In a terminal[,:] `regent setup`/, "`regent setup`")
      .replace(
        /Sign in again in Settings(?: →|,) API [Kk]eys/,
        "Sign in again with `regent providers login chatgpt`",
      )
      // `keys set` keeps keys; the doctor names the setting the address is in.
      .replace(
        /check its address in Settings(?: →|,) API [Kk]eys/,
        "check its address with `regent doctor`",
      )
      .replace(/(Check [^.]*?) in Settings(?: →|,) Model/g, "$1 with `regent doctor`")
      .replace(new RegExp(`Open ${PAGE}`, "g"), (_, page: string) => `Use ${command(page)}`)
      .replace(new RegExp(`in ${PAGE}`, "g"), (_, page: string) => `with ${command(page)}`)
      .replace(new RegExp(PAGE, "g"), (_, page: string) => command(page))
      .replace(/(?<![\\/\w-])(?:regent-)?deacon(?![\w./\\-])/g, "engine")
      .replace(/ — /g, ": ")
  );
}
