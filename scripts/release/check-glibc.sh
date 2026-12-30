#!/usr/bin/env bash
# check-glibc.sh <program>...: none of them may need a newer Linux than install.sh
# asks for. GitHub's "ubuntu-latest" moved on, and an engine built there didn't
# start on Ubuntu 24.04 (0.2.0, for two minutes on 30 December 2026).
set -euo pipefail
most="$(sed -n 's/^NEEDS_GLIBC="\(.*\)"$/\1/p' "$(dirname "$0")/../install.sh")"
[ -n "$most" ]
for program in "$@"; do
  needs="$(grep -aoE 'GLIBC_2\.[0-9]+' "$program" | sort -uV | tail -1 | cut -d_ -f2)"
  if [ "$(printf '%s\n' "$needs" "$most" | sort -V | tail -1)" != "$most" ]; then
    echo "::error::$program needs glibc $needs, and Regent promises to run on $most"
    exit 1
  fi
  echo "$program: glibc $needs"
done
