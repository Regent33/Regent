/** A line typed or pasted in this terminal that never shows, such as a key.
 * Undefined: they left with Esc or Ctrl-C. */
export function hiddenLine(question: string): Promise<string | undefined> {
  const { stdin, stdout } = process;
  stdout.write(question);
  stdin.setRawMode(true);
  stdin.setEncoding("utf8");
  stdin.resume();
  return new Promise((resolve) => {
    let line = "";
    const end = (value: string | undefined) => {
      stdin.off("data", read);
      stdin.setRawMode(false);
      stdin.pause();
      stdout.write("\n");
      resolve(value);
    };
    const read = (typed: string) => {
      if (typed === "\u001b") return end(undefined);
      if (typed.startsWith("\u001b")) return; // an arrow, not a letter
      for (const one of typed) {
        if (one === "\u0003") return end(undefined);
        if (one === "\r" || one === "\n") return end(line);
        line = one === "\u007f" || one === "\b" ? line.slice(0, -1) : line + one;
      }
    };
    stdin.on("data", read);
  });
}
