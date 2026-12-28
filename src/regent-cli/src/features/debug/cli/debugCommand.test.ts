import { expect, test } from "bun:test";
import { redactYaml, withoutAnswers } from "./debugCommand.ts";

// The same made-up settings as the App's test (src-tauri/src/tests/diagnostics.rs).
const CONFIG = `model:
  default: some-model
  base_url: https://me:hunter2@example.com/v1
http:
  token: s3cret-1
providers:
  mine: {api_key_env: s3cret-2, kind: openai}
  list:
  - token: s3cret-3
    note: s3cret-4
mcp:
  servers:
    files:
      command: npx
      args:
      - --api-key
      - s3cret-5
      enabled: true
    web:
      url: https://example.com/mcp?key=s3cret-6
      env:
        MY_PAT: s3cret-9
      headers: {X-Mine: s3cret-10}
alerts:
  webhook_url: https://hooks.example.com/s3cret-11
Password: |
  s3cret-7

  s3cret-8
memory:
  home: D:/notes
`;

test("settings keep their shape but no secret value", () => {
  for (const text of [CONFIG, CONFIG.replaceAll("\n", "\r\n")]) {
    const shown = redactYaml(text);
    expect(shown).not.toContain("s3cret");
    expect(shown).not.toContain("hunter2");
    for (const kept of [
      "default: some-model",
      "@example.com/v1",
      "command: npx",
      "enabled: true",
      "home: D:/notes",
      "  token: ***redacted***",
    ]) {
      expect(shown).toContain(kept);
    }
  }
});

test("a scheduled job's answer is left out of the log", () => {
  const log = 'INFO cron tick job="mail" status=Ok summary="Your bank wrote: \\n hello"\nINFO next';
  const shown = withoutAnswers(log);
  expect(shown).toContain('job="mail" status=Ok');
  expect(shown).toContain("INFO next");
  expect(shown).not.toContain("bank");
});

test("what was learned from a chat is left out of the log", () => {
  const log =
    'INFO background review complete parent=a review=b outcome="user: my salary is 4321 pesos"\nINFO next';
  const shown = withoutAnswers(log);
  expect(shown).toContain("review=b");
  expect(shown).toContain("INFO next");
  expect(shown).not.toContain("4321");
});
