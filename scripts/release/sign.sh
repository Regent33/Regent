#!/usr/bin/env bash
# sign.sh <file>...: writes <file>.sig, an Ed25519 signature as 128 hex digits,
# and checks it with the public key that Regent has built in. Runs in the
# `release` environment on GitHub, in a job that builds nothing: the key is in
# $REGENT_SIGNING_KEY (PEM), and no dependency's code runs beside it.
# Until the first key is made (new-signing-key.ps1) it does nothing.
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
signers="${REGENT_SIGNERS:-$root/src/shared/contracts/releaseSigners.json}"
# The newest key is the last one; older ones still count for older releases.
public="$(tr -d ' \r\n' < "$signers" | grep -oE '"public":"[0-9a-f]{64}"' | tail -1 | cut -d'"' -f4 || true)"
if [ -z "$public" ]; then
  echo "releases aren't signed yet: no key in $signers"
  exit 0
fi
if [ -z "${REGENT_SIGNING_KEY:-}" ]; then
  echo "::error::REGENT_SIGNING_KEY isn't set in the release environment" >&2
  exit 1
fi

umask 077
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
printf '%s\n' "$REGENT_SIGNING_KEY" > "$work/own"
# These 12 bytes stand before the 32 of every Ed25519 public key.
printf '%b' "$(printf '302a300506032b6570032100%s' "$public" | sed 's/../\\x&/g')" > "$work/public.der"

for file in "$@"; do
  openssl pkeyutl -sign -rawin -inkey "$work/own" -in "$file" -out "$work/sig"
  if ! openssl pkeyutl -verify -rawin -pubin -keyform DER -inkey "$work/public.der" \
    -in "$file" -sigfile "$work/sig" > /dev/null; then
    echo "::error::the key on GitHub isn't the one Regent knows ($public)" >&2
    exit 1
  fi
  od -An -v -tx1 "$work/sig" | tr -d ' \n' > "$file.sig"
  echo >> "$file.sig"
  echo "signed $file"
done
