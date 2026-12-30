# ADR-056: Subscriptions, only the way their makers allow

**Status:** Accepted, 27 December 2026.

**Context:** "Can we use our ChatGPT and Claude subscription as the LLM provider? Add Google as
well if possible." Other open-source agents do, by using the sign-in of the maker's own coding
program (its client id, its private address, and for Claude its name and tool names, so the request
looks like that program's). That breaks when the maker changes something, and it is the user's
account that is at risk. The makers' own pages, read on 27 December 2026:

- **OpenAI** has "Sign in with ChatGPT" for open-source apps that run on somebody's own computer:
  [token sharing](https://developers.openai.com/siwc/token-sharing-open-source). No request for
  approval is needed, and it works on the Go, Plus, Pro and Business plans.
- **Anthropic** does not permit other developers to offer the Claude.ai login in their own apps, or
  to send requests on a user's Free, Pro, Max or Ultra plan:
  [legal and compliance](https://code.claude.com/docs/en/legal-and-compliance). Max, Ultra and Team
  include [monthly credit](https://support.claude.com/en/articles/17154008-monthly-api-credits-for-max-ultra-and-team-plans)
  for an API key.
- **Google** forbids it too, but for seven named apps in a trial until 9 January 2027. AI Pro and
  Ultra include [monthly credit](https://aistudio.google.com/docs/google-ai-plans) for a key.

**Decision:**

- ChatGPT is a provider that is signed in to (`ProviderKind::ChatGpt`), with OpenAI's documented
  flow and nothing else. It is not in `ProviderKind::ALL`, which lists what takes a key.
- Claude and Google are not. Settings says so, and how to claim the credit for a key.
- The token goes to OpenAI's address only, whatever `base_url` the config names. It is kept in the
  computer's key store (the connectors' `Vault`), never in a file, a log or an answer to the App.
  Since 28 December 2026 it is locked there with a key in Regent's folder (`auth/half.rs`): on
  Windows every program of the same user can read the key store, a sandboxed command too.
- Every sign-in and sign-out makes a new key. The chat apps run beside the App, and see by it that
  the token they hold is no longer good.
- Only the owner can sign in or out (`admin_policy`), not the agent.
- The plan speaks the Responses format, so it has an adapter of its own
  (`regent-providers/src/infra/chatgpt`). Pictures go to it through `vision_plan`; the tools that
  send a whole video or PDF to an address still need a model with a key.

**Addition, 30 December 2026: plans with a key.** "Add also other subs plan ai providers as well." Some
plans give the customer a key, so nothing has to be imitated. What counts is whether the maker
allows any agent, or only programs it names. Read on 30 December 2026:

| Plan | What its maker says | In Regent |
|---|---|---|
| [OpenCode Go](https://opencode.ai/docs/go/) | "designed for OpenCode and other coding agents" | `opencode-go` |
| [Alibaba Token Plan](https://www.alibabacloud.com/help/en/model-studio/more-tools) | for AI programming tools "and OpenClaw-type agents" | `alibaba-plan` |
| [Xiaomi MiMo Token Plan](https://mimo.mi.com/docs/en-US/tokenplan/Token%20Plan/subscription) | for programming tools "such as OpenClaw, OpenCode, etc." | `mimo-plan` |
| [StepFun Step Plan](https://platform.stepfun.ai/docs/en/step-plan/integrations/reasoning-api) | "a variety of Agent tools and coding assistants" | `stepfun-plan` |
| [MiniMax Token Plan](https://platform.minimax.io/docs/token-plan/other-tools.md) | any tool that "accepts a custom Base URL and API Key" | `minimax`, same address |
| [Z.ai GLM Coding Plan](https://docs.z.ai/devpack/tool/others.md) | only "officially supported tools", which it names | no |
| Kimi Code | names some programs; no rule for others found | no |
| [xAI SuperGrok](https://x.ai/news/grok-opencode) | signed in to, in apps xAI has an agreement with | no |
| [GitHub Copilot](https://docs.github.com/en/copilot/how-tos/copilot-sdk/setup/github-oauth) | open to any app through its SDK, with a GitHub App of one's own | not yet |

Each is a `ProviderKind` in `ALL`, because it takes a key. The key goes to the plan's address only
(`key_hosts.rs`), never to the maker's pay-as-you-go one. OpenCode asks other agents to say their own name and which
conversation a request is from, and refuses them otherwise. Regent does (`introduction`), and scrambles the chat's
name. These rules are for agents a person works
with: they don't allow a plan as the engine of somebody's own service.

**Consequences:**

- A plan that is used up counts like an empty account: stand-ins take over, and Regent says so.
- A computer without a key store (a Linux server without a desktop) can't sign in.
- An older Regent can't read a config with `kind: chatgpt` in it, and asks to sign in again after a
  newer one has locked the sign-in.
- When Anthropic or Google open a way for apps like this one, it can be added beside ChatGPT's.
