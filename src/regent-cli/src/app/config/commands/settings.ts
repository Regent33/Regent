// Settings, keys and characters. Split from `ops.ts` (file-size rule).
import type { CommandSpec } from "@app/config/commandSpec.ts";
import { UPDATE_COMMAND } from "./controls.ts";

export const SETTINGS_COMMANDS: readonly CommandSpec[] = [
  {
    name: "config",
    group: "config",
    summary: "every setting: list, set, unset, validate",
    subcommands: [
      ["list", "keys you have changed (--all for every key, --json for scripts)"],
      ["set <key> <value>", "change one, validated against the real schema first"],
      ["unset <key>", "remove one: the repair for a typo'd key"],
      ["validate", "check config.yaml, also when Regent doesn't start"],
    ],
    flags: [
      { name: "all", type: "boolean", doc: "list: every key, not only the ones you changed" },
      { name: "json", type: "boolean", doc: "list: one JSON document instead of prose" },
    ],
    examples: [
      "regent config set chat.show_thinking false",
      'regent config set tools.deferred \'["calc","weather"]\'',
      "regent config unset model.defalut",
      "regent config validate",
    ],
    seeAlso: ["doctor", "security"],
  },
  {
    name: "space",
    group: "config",
    summary: "a separate Regent with its own keys, settings and chats",
    subcommands: [
      ["list", "the ones there are"],
      ["create <name>", "make one; `regent --space <name> setup` sets it up"],
      ["delete <name> --force", "delete one with everything in it, for good"],
    ],
    flags: [{ name: "force", type: "boolean", doc: "delete without confirmation" }],
    examples: ["regent space create work", "regent --space work chat"],
  },
  {
    name: "setup",
    group: "config",
    summary: "choose the provider, the model and the key",
    flags: [
      { name: "provider", type: "string", doc: "provider name" },
      { name: "model", type: "string", doc: "default model id" },
      { name: "base-url", type: "string", doc: "override the endpoint" },
      {
        name: "key-stdin",
        type: "boolean",
        doc: "read the API key from stdin (never command history)",
      },
    ],
    examples: ["regent setup --provider anthropic --model claude-sonnet-5-5"],
  },
  UPDATE_COMMAND,
  {
    name: "migrate",
    group: "config",
    summary: "bring over a Hermes or OpenClaw install (shows first, --apply does it)",
    flags: [
      { name: "home", type: "string", doc: "the install to import from" },
      { name: "apply", type: "boolean", doc: "actually write (default is a dry run)" },
    ],
    examples: ["regent migrate hermes", "regent migrate openclaw --apply"],
  },
  {
    name: "keys",
    group: "config",
    summary: "your API keys: list, set, remove, lock",
    subcommands: [
      ["list", "the keys you have set, masked"],
      ["set <NAME> --stdin", "add or update one, read from stdin"],
      ["rm <NAME>", "remove one"],
      ["move [<FROM> <TO>]", "list the pending key moves, or do one"],
      [
        "lock",
        "only your user on this computer can open them. Stops a copied file or backup, not a program that runs as you",
      ],
      ["unlock", "save them as plain text again"],
    ],
    flags: [
      { name: "all", type: "boolean", doc: "list: also every key you could set" },
      { name: "stdin", type: "boolean", doc: "set: read the key from a pipe" },
    ],
    examples: [
      "regent keys list",
      "regent keys set ANTHROPIC_API_KEY --stdin",
      "regent keys move REGENT_API_KEY GROQ_API_KEY",
    ],
    seeAlso: ["providers", "doctor"],
  },
  {
    name: "profile",
    group: "config",
    summary: "who you talk to: each has its own character and notes about you",
    needsDeacon: true,
    usage: [
      "regent profile list | create <name> | switch <name>",
      "regent profile rename <name> <new name> | delete <name> [--force]",
      "regent profile picture <name> <file | remove>",
    ],
    flags: [{ name: "force", type: "boolean", doc: "delete without asking" }],
    seeAlso: ["soul", "about", "agents", "space"],
  },
  {
    name: "soul",
    group: "config",
    summary: "read or change his character",
    needsDeacon: true,
    subcommands: [
      ["show", "read it"],
      ['set "<text>"', "write a new one"],
      ['add "<text>"', "one more line"],
      ["edit", "change it in your editor"],
      ["clear", "back to the character he came with; asks first"],
    ],
    examples: ['regent soul add "Keep answers short."'],
    seeAlso: ["about", "profile"],
  },
  {
    name: "about",
    group: "config",
    summary: "read or change what he knows about you",
    needsDeacon: true,
    usage: ["regent about", 'regent about [<part>] <set|add|edit|clear> "<text>"'],
    subcommands: [
      ["show", "read it"],
      ['set "<text>"', "write a new one"],
      ["edit", "change it in your editor"],
      ["clear", "all of it goes; asks first"],
      [
        "identity|preferences|habits|constraints|goals",
        "one part of it, with set, add, edit and clear of its own",
      ],
    ],
    examples: ['regent about preferences add "I like short answers"'],
    seeAlso: ["soul", "profile"],
  },
];
