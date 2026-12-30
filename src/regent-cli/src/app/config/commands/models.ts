// Who answers, and what Regent may use. Split from `core.ts` (file-size rule).
import type { CommandSpec } from "@app/config/commandSpec.ts";

export const MODEL_COMMANDS: readonly CommandSpec[] = [
  {
    name: "model",
    group: "model",
    summary: "which model answers, how long it thinks, and who steps in",
    needsDeacon: true,
    subcommands: [
      ["list", "every model the configured providers offer, and the servers you run"],
      ["set <id>", "switch the active model"],
      [
        "effort [default|low|medium|high|xhigh|max|ultra|status]",
        "how hard the model thinks; ultra also plans, uses agents and checks (slowest, costs the most)",
      ],
      [
        "thinking [on|off|status]",
        "off: the model answers without thinking, or thinks the least it can",
      ],
      ["fast [on|off|status]", "answers from the provider's fast queue, at a higher price"],
      [
        "local [kind] [url]",
        "servers you run (ollama, llamacpp, lmstudio, vllm, litellm): add one, set its URL",
      ],
      ["fallback on|off|status", "if the main model fails, try your other models automatically"],
      [
        "jobs [<job> <provider>/<model>|same]",
        "a model of its own for summaries, agents, learning or messaging",
      ],
    ],
    flags: [{ name: "force", type: "boolean", doc: "set: also a model that is on no list" }],
    examples: [
      "regent model list",
      "regent model effort low",
      "regent model set claude-opus-5-6",
      "regent model local llamacpp",
      "regent model fallback off",
      "regent model jobs summaries openrouter/openai/gpt-6-luna",
    ],
    seeAlso: ["providers", "keys", "vision", "mom"],
  },
  {
    name: "vision",
    group: "model",
    summary: "which model looks at pictures and the screen",
    needsDeacon: true,
    subcommands: [
      ["set <provider> <model>", "the model that reads screens and images (auto: the chat model)"],
      ["point <provider> <model>", "the model that points at things (same: the vision model)"],
    ],
    examples: ["regent vision set openrouter z-ai/glm-5.3-flash", "regent vision point same"],
    seeAlso: ["model", "providers"],
  },
  {
    name: "providers",
    group: "model",
    summary: "who runs the models: add, remove, test",
    subcommands: [
      ["list", "configured providers"],
      ["add <name>", "add one"],
      ["remove <name>", "drop one"],
      ["test <name>", "ask it something small, to see that it answers"],
      ["login chatgpt", "use your ChatGPT plan, without an API key"],
      ["logout chatgpt", "stop using it"],
    ],
    flags: [
      { name: "kind", alias: "k", type: "string", doc: "provider kind (anthropic, openai, …)" },
      { name: "base-url", type: "string", doc: "override the endpoint" },
      {
        name: "key-env",
        type: "string",
        doc: "the name its API key is saved under; not for a server you run",
      },
      { name: "models", alias: "m", type: "string", doc: "comma-separated model ids" },
      {
        name: "another-account",
        type: "boolean",
        doc: "sign in to ChatGPT with another account than last time",
      },
    ],
    examples: [
      "regent providers add groq -k groq --key-env GROQ_API_KEY -m openai/gpt-oss-120b",
      "regent providers add mine -k llamacpp --base-url http://localhost:8080 -m qwen3",
    ],
  },
  {
    name: "skills",
    group: "model",
    summary: "what Regent has learned to do: list, view, create, opt-out",
    needsDeacon: true,
    subcommands: [
      ["list", "every skill, with what it is for"],
      ["view <name>", "read one"],
      ["create <name>", "add one of your own, with --description and --body or --file"],
      ["opt-out <name>", "put one away; Regent doesn't use it any more"],
    ],
    flags: [
      { name: "json", type: "boolean", doc: "list, view: one JSON document instead of prose" },
      { name: "description", type: "string", doc: "what the skill is for" },
      { name: "body", type: "string", doc: "the skill text" },
      { name: "file", type: "string", doc: "read the body from a file instead" },
    ],
    examples: [
      "regent skills list",
      'regent skills create deploy --description "Ships the site." --file ./deploy.md',
    ],
  },
  {
    name: "tools",
    group: "model",
    summary: "what Regent may use: list, turn on, turn off",
    subcommands: [
      ["list", "every tool in the session catalog"],
      ["enable <tool>", "turn one back on"],
      ["disable <tool>", "keep one out of the catalog"],
    ],
    flags: [
      { name: "force", type: "boolean", doc: "change a tool that isn't on the list now" },
      { name: "json", type: "boolean", doc: "list: one JSON document instead of prose" },
    ],
    examples: ["regent tools list", "regent tools disable web_search"],
  },
];
