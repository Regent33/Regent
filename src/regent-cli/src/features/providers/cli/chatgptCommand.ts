// `regent providers login|logout chatgpt`: the owner's ChatGPT plan instead of
// an API key. They sign in at OpenAI in their browser; the engine waits for it.
import { out, printError } from "@app/cli/runtime.ts";
import { openSignIn } from "@shared/infrastructure/signInPage.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";

export const CHATGPT = "chatgpt";
const LOOK_AGAIN_MS = 1500;

interface PlanStatus {
  signed_in: boolean;
  who?: string | null;
  waiting: boolean;
  error?: string | null;
}

export async function planCommand(
  client: IRpcClient,
  sub: "login" | "logout",
  rest: string[] = [],
  open: (url: string) => Promise<void> = openSignIn,
  wait: () => Promise<void> = () => new Promise((done) => setTimeout(done, LOOK_AGAIN_MS)),
): Promise<number> {
  if (sub === "logout") {
    const res = await client.call<PlanStatus>("chatgpt.sign_out", {}, 30_000);
    if (!res.ok) return failed(res.error.message);
    out(`${style.pass("✓")} signed out of ChatGPT`);
    if (res.value.error) out(style.grey(res.value.error));
    return 0;
  }
  const wrong = rest.find((word) => word !== "--another-account");
  if (wrong !== undefined) return failed(`${wrong}? Only --another-account goes with it.`);
  const another = rest.length > 0 ? { another: true } : {};
  const page = await client.call<{ url: string }>("chatgpt.sign_in", another, 30_000);
  if (!page.ok) return failed(page.error.message);
  out(
    "Sign in to ChatGPT in your browser, on this computer. If it doesn't open, use this address:",
  );
  out(style.teal(page.value.url));
  // Without a browser there is still the address on the screen.
  await open(page.value.url).catch(() => {});
  for (;;) {
    await wait();
    const res = await client.call<PlanStatus>("chatgpt.status", {}, 30_000);
    if (!res.ok) return failed(res.error.message);
    const plan = res.value;
    if (plan.waiting) continue;
    if (plan.error) return failed(plan.error);
    if (!plan.signed_in) return failed("The sign-in didn't work. Try again.");
    out(`${style.pass("✓")} signed in${plan.who ? ` as ${plan.who}` : ""}`);
    out(style.grey("Pick one of its models with `regent model`."));
    return 0;
  }
}

function failed(why: string): number {
  printError(why);
  return 1;
}
