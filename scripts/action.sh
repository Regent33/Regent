#!/usr/bin/env bash
# What `action.yml` runs: one task, in the repository that was checked out.
set -euo pipefail

# Bash calculates with it, and would run what stands in brackets.
case "$MINUTES" in ''|*[!0-9]*) echo "::error::minutes has to be a whole number"; exit 2 ;; esac

# JSON is YAML too, and jq puts the quotes where they belong.
jq -n --arg kind "$PROVIDER" --arg model "$MODEL" --arg url "$BASE_URL" --arg dollars "$DOLLARS" '{
  providers: {ci: ({kind: $kind, api_key_env: "REGENT_ACTION_KEY", models: [$model]}
    + (if $url == "" then {} else {base_url: $url} end))},
  agents_defaults: {primary: {provider: "ci", model: $model}, auto_fallback: false},
  memory: {embeddings: false}
} + (if $dollars == "" then {} else {limits: {dollars_a_day: ($dollars | tonumber)}} end)' \
  > "$REGENT_HOME/config.yaml"

options=(--json --timeout "$((MINUTES * 60))")
[ "$ALLOW_ALL" != true ] || options+=(--yes)
code=0
said="$(printf '%s' "$TASK" | "$REGENT_HOME/bin/regent-cli" ask "${options[@]}")" || code=$?

answer="$(jq -r '.answer // empty' <<< "$said" 2>/dev/null || printf '%s' "$said")"
# An end that no answer can contain by chance or on purpose.
end="end-$(od -An -N16 -tx1 /dev/urandom | tr -d ' \n')"
printf 'answer<<%s\n%s\n%s\n' "$end" "$answer" "$end" >> "$GITHUB_OUTPUT"
printf '%s\n' "$answer" >> "$GITHUB_STEP_SUMMARY"
# Shown in the log without GitHub taking a line of it for a command.
printf '::stop-commands::%s\n%s\n::%s::\n' "$end" "$answer" "$end"
refused="$(jq -r '.denied_approvals // 0' <<< "$said" 2>/dev/null || echo 0)"
[ "$refused" = 0 ] || echo "::notice::Regent was refused $refused actions. \`allow_all: true\` allows them."
exit "$code"
